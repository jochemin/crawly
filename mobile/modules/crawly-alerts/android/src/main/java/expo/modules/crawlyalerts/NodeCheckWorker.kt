package expo.modules.crawlyalerts

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

/**
 * Checks every watched node against /api/v2/node/{address}. A node is "up" when Crawly can
 * currently connect to it (incoming = true) and "down" when it cannot. The first check of a node
 * only records its state; later checks notify on a change. Unknown nodes (404) and network
 * errors are skipped, so a phone without signal never raises false alarms.
 */
class NodeCheckWorker(appContext: Context, params: WorkerParameters) : CoroutineWorker(appContext, params) {

  override suspend fun doWork(): Result = withContext(Dispatchers.IO) {
    val store = AlertStore(applicationContext)
    if (!store.enabled || store.baseUrl.isEmpty()) return@withContext Result.success()
    for (node in store.nodes()) {
      val now = fetchState(store.baseUrl, node.address) ?: continue
      val before = store.state(node.address)
      store.setState(node.address, now)
      if (before != null && before != now) notify(node, now)
    }
    Result.success()
  }

  private fun fetchState(baseUrl: String, address: String): String? {
    var conn: HttpURLConnection? = null
    return try {
      val url = URL("$baseUrl/api/v2/node/" + URLEncoder.encode(address, "UTF-8").replace("+", "%20"))
      conn = (url.openConnection() as HttpURLConnection).apply {
        connectTimeout = 15_000
        readTimeout = 20_000
        setRequestProperty("Accept", "application/json")
        setRequestProperty("User-Agent", "Crawly-Android-Alerts")
      }
      if (conn.responseCode != 200) return null
      val body = conn.inputStream.bufferedReader().use { it.readText() }
      val json = JSONObject(body)
      if (!json.has("incoming")) return null
      if (json.optBoolean("incoming", false)) "up" else "down"
    } catch (e: Exception) {
      null
    } finally {
      conn?.disconnect()
    }
  }

  private fun notify(node: WatchedNode, state: String) {
    val ctx = applicationContext
    if (Build.VERSION.SDK_INT >= 33 &&
      ContextCompat.checkSelfPermission(ctx, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
    ) return
    val manager = ctx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    if (Build.VERSION.SDK_INT >= 26 && manager.getNotificationChannel(CHANNEL_ID) == null) {
      manager.createNotificationChannel(
        NotificationChannel(CHANNEL_ID, "My Nodes alerts", NotificationManager.IMPORTANCE_DEFAULT).apply {
          description = "When a node you watch goes down or comes back"
        }
      )
    }
    val name = node.label.ifBlank { node.address }
    val title = if (state == "down") "$name is unreachable" else "$name is back online"
    val text = if (state == "down") {
      "Crawly can no longer connect to ${node.address}. Check that the node is running and port 8333 is open."
    } else {
      "Crawly can connect to ${node.address} again."
    }
    val launch = ctx.packageManager.getLaunchIntentForPackage(ctx.packageName)
    val pending = launch?.let {
      PendingIntent.getActivity(ctx, 0, it, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }
    val notification = NotificationCompat.Builder(ctx, CHANNEL_ID)
      .setSmallIcon(ctx.applicationInfo.icon)
      .setContentTitle(title)
      .setContentText(text)
      .setStyle(NotificationCompat.BigTextStyle().bigText(text))
      .setAutoCancel(true)
      .apply { if (pending != null) setContentIntent(pending) }
      .build()
    try {
      NotificationManagerCompat.from(ctx).notify(node.address.hashCode(), notification)
    } catch (e: SecurityException) {
      // permission revoked between the check and the call
    }
  }

  companion object {
    const val UNIQUE_NAME = "crawly-node-alerts"
    const val CHANNEL_ID = "node_alerts"
  }
}
