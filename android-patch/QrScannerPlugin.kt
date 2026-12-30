package com.songxwn.cosrelight

import android.Manifest
import android.app.Activity
import android.graphics.Color
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.ViewGroup
import android.webkit.WebView
import android.widget.Button
import android.widget.FrameLayout
import android.widget.TextView
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleOwner
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * Self-contained QR scanner for importing the desktop configuration.
 *
 * Uses CameraX for the preview / frame analysis and the pure-Java ZXing core
 * decoder. It deliberately has NO Google Play Services / ML Kit dependency, so
 * it also works on devices without Google services.
 *
 * One Tauri command is exposed:
 * - scanQr: requests the CAMERA runtime permission if needed, overlays a camera
 *   preview with a cancel button, resolves with `{ content: "<decoded text>" }`
 *   when a QR code is found, or rejects with "cancelled" / a friendly error.
 */
@TauriPlugin(
    permissions = [
        Permission(strings = [Manifest.permission.CAMERA], alias = "camera")
    ]
)
class QrScannerPlugin(private val activity: Activity) : Plugin(activity) {
  private var webView: WebView? = null
  private var savedInvoke: Invoke? = null
  private var overlay: FrameLayout? = null
  private var previewView: PreviewView? = null
  private var cameraProvider: ProcessCameraProvider? = null
  private var analysisExecutor: ExecutorService? = null
  private var lastDecodeAt = 0L
  private val mainHandler = Handler(Looper.getMainLooper())
  private val qrReader = QRCodeReader()
  private val decodeHints: Map<DecodeHintType, Any> = mapOf(
    DecodeHintType.TRY_HARDER to true,
    DecodeHintType.CHARACTER_SET to "UTF-8",
    DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE)
  )

  override fun load(webView: WebView) {
    super.load(webView)
    this.webView = webView
  }

  @Command
  fun scanQr(invoke: Invoke) {
    if (savedInvoke != null) {
      invoke.reject("扫码正在进行中，请先完成或取消当前扫码")
      return
    }
    if (!isPermissionDeclared(PERMISSION_ALIAS_CAMERA)) {
      invoke.reject("缺少相机权限声明，请安装最新版本后重试")
      return
    }
    if (getPermissionState(PERMISSION_ALIAS_CAMERA) != PermissionState.GRANTED) {
      savedInvoke = invoke
      try {
        requestPermissionForAlias(PERMISSION_ALIAS_CAMERA, invoke, "cameraPermissionCallback")
      } catch (ex: Exception) {
        savedInvoke = null
        invoke.reject("无法请求相机权限：${ex.message ?: "未知错误"}")
      }
      return
    }
    startScan(invoke)
  }

  @PermissionCallback
  fun cameraPermissionCallback(invoke: Invoke) {
    val pending = savedInvoke ?: invoke
    if (getPermissionState(PERMISSION_ALIAS_CAMERA) != PermissionState.GRANTED) {
      savedInvoke = null
      pending.reject("需要相机权限才能扫描配置二维码，请在系统设置中允许 CosRelight 使用相机后重试")
      return
    }
    savedInvoke = pending
    startScan(pending)
  }

  private fun startScan(invoke: Invoke) {
    if (Looper.myLooper() != Looper.getMainLooper()) {
      mainHandler.post { startScan(invoke) }
      return
    }
    val parent = webView?.parent as? ViewGroup
    if (parent == null) {
      savedInvoke = null
      invoke.reject("无法启动扫码：无法获取相机预览容器")
      return
    }
    // Remove any stale overlay / binding from a previous attempt synchronously.
    cleanupCamera()
    savedInvoke = invoke
    try {
      val container = FrameLayout(activity).apply {
        layoutParams = FrameLayout.LayoutParams(
          ViewGroup.LayoutParams.MATCH_PARENT,
          ViewGroup.LayoutParams.MATCH_PARENT
        )
        setBackgroundColor(Color.BLACK)
      }
      val preview = PreviewView(activity).apply {
        layoutParams = FrameLayout.LayoutParams(
          ViewGroup.LayoutParams.MATCH_PARENT,
          ViewGroup.LayoutParams.MATCH_PARENT
        )
        implementationMode = PreviewView.ImplementationMode.COMPATIBLE
      }
      container.addView(preview)

      val hint = TextView(activity).apply {
        text = "将桌面端「配置二维码」放入画面中"
        setTextColor(Color.WHITE)
        textSize = 15f
        gravity = Gravity.CENTER
        setBackgroundColor(Color.argb(165, 0, 0, 0))
        setPadding(dp(18), dp(12), dp(18), dp(12))
        layoutParams = FrameLayout.LayoutParams(
          ViewGroup.LayoutParams.MATCH_PARENT,
          ViewGroup.LayoutParams.WRAP_CONTENT,
          Gravity.TOP
        ).apply { topMargin = dp(56) }
      }
      container.addView(hint)

      val cancel = Button(activity).apply {
        text = "取消扫码"
        setOnClickListener { cancelScan() }
        layoutParams = FrameLayout.LayoutParams(
          ViewGroup.LayoutParams.WRAP_CONTENT,
          ViewGroup.LayoutParams.WRAP_CONTENT,
          Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
        ).apply { bottomMargin = dp(48) }
      }
      container.addView(cancel)

      overlay = container
      previewView = preview
      lastDecodeAt = 0L
      parent.addView(container)

      val future = ProcessCameraProvider.getInstance(activity)
      future.addListener({
        if (savedInvoke == null) {
          return@addListener
        }
        try {
          val provider = future.get()
          cameraProvider = provider
          val previewUseCase = Preview.Builder().build().also {
            it.setSurfaceProvider(preview.surfaceProvider)
          }
          @Suppress("DEPRECATION")
          val analysisUseCase = ImageAnalysis.Builder()
            .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
            .setTargetResolution(android.util.Size(1280, 720))
            .build()
          val executor = Executors.newSingleThreadExecutor()
          analysisExecutor = executor
          analysisUseCase.setAnalyzer(executor) { image -> analyzeImage(image) }
          provider.unbindAll()
          provider.bindToLifecycle(
            activity as LifecycleOwner,
            CameraSelector.DEFAULT_BACK_CAMERA,
            previewUseCase,
            analysisUseCase
          )
        } catch (ex: Exception) {
          rejectScan("无法启动相机：${ex.message ?: "请检查相机是否被其他应用占用"}")
        }
      }, ContextCompat.getMainExecutor(activity))
    } catch (ex: Exception) {
      rejectScan("无法启动扫码：${ex.message ?: "未知错误"}")
    }
  }

  private fun cancelScan() {
    val pending = savedInvoke
    savedInvoke = null
    cleanupCamera()
    pending?.reject("cancelled")
  }

  private fun rejectScan(message: String) {
    val pending = savedInvoke
    savedInvoke = null
    cleanupCamera()
    pending?.reject(message)
  }

  private fun cleanupCamera() {
    if (Looper.myLooper() != Looper.getMainLooper()) {
      mainHandler.post { cleanupCamera() }
      return
    }
    try {
      cameraProvider?.unbindAll()
    } catch (_: Exception) {
    }
    cameraProvider = null
    try {
      analysisExecutor?.shutdownNow()
    } catch (_: Exception) {
    }
    analysisExecutor = null
    overlay?.let { view ->
      (view.parent as? ViewGroup)?.removeView(view)
    }
    overlay = null
    previewView = null
  }

  private fun dp(value: Int): Int {
    return (value * activity.resources.displayMetrics.density).toInt()
  }

  private fun analyzeImage(image: ImageProxy) {
    if (savedInvoke == null || overlay == null) {
      image.close()
      return
    }
    val now = android.os.SystemClock.elapsedRealtime()
    if (now - lastDecodeAt < 80) {
      image.close()
      return
    }
    lastDecodeAt = now
    try {
      val text = decodeQr(image)
      if (!text.isNullOrEmpty()) {
        mainHandler.post {
          val pending = savedInvoke
          if (pending != null) {
            savedInvoke = null
            val result = JSObject()
            result.put("content", text)
            pending.resolve(result)
          }
          cleanupCamera()
        }
      }
    } catch (_: Throwable) {
      // A single bad frame must never crash the scanner; try the next frame.
    } finally {
      try {
        image.close()
      } catch (_: Exception) {
      }
    }
  }

  private fun decodeQr(image: ImageProxy): String? {
    val plane = image.planes[0]
    val buffer = plane.buffer
    val srcW = image.width
    val srcH = image.height
    if (srcW <= 0 || srcH <= 0) {
      return null
    }
    val rowStride = plane.rowStride
    val pixelStride = plane.pixelStride
    val step = if (srcW >= 800) 2 else 1
    val outW = srcW / step
    val outH = srcH / step
    if (outW <= 0 || outH <= 0) {
      return null
    }
    val luma = ByteArray(outW * outH)
    val row = ByteArray(rowStride)
    buffer.rewind()
    for (oy in 0 until outH) {
      val y = oy * step
      val position = y * rowStride
      if (position >= buffer.limit()) {
        break
      }
      buffer.position(position)
      val length = minOf(rowStride, buffer.remaining())
      buffer.get(row, 0, length)
      val base = oy * outW
      for (ox in 0 until outW) {
        val x = ox * step
        val index = if (pixelStride == 1) x else x * pixelStride
        if (index < length) {
          luma[base + ox] = row[index]
        }
      }
    }

    val rotated = when (image.imageInfo.rotationDegrees) {
      90 -> rotate90(luma, outW, outH, true)
      180 -> rotate180(luma, outW, outH)
      270 -> rotate90(luma, outW, outH, false)
      else -> Triple(outW, outH, luma)
    }
    val (width, height, data) = rotated
    val source = PlanarYUVLuminanceSource(data, width, height, 0, 0, width, height, false)
    val bitmap = BinaryBitmap(HybridBinarizer(source))
    return try {
      qrReader.decode(bitmap, decodeHints).text
    } catch (_: Exception) {
      null
    }
  }

  private fun rotate90(src: ByteArray, w: Int, h: Int, clockwise: Boolean): Triple<Int, Int, ByteArray> {
    val out = ByteArray(w * h)
    for (y in 0 until h) {
      for (x in 0 until w) {
        val value = src[y * w + x]
        if (clockwise) {
          val dx = h - 1 - y
          val dy = x
          out[dy * h + dx] = value
        } else {
          val dx = y
          val dy = w - 1 - x
          out[dy * h + dx] = value
        }
      }
    }
    return Triple(h, w, out)
  }

  private fun rotate180(src: ByteArray, w: Int, h: Int): Triple<Int, Int, ByteArray> {
    val out = ByteArray(w * h)
    for (y in 0 until h) {
      for (x in 0 until w) {
        out[(h - 1 - y) * w + (w - 1 - x)] = src[y * w + x]
      }
    }
    return Triple(w, h, out)
  }

  companion object {
    private const val PERMISSION_ALIAS_CAMERA = "camera"
  }
}
