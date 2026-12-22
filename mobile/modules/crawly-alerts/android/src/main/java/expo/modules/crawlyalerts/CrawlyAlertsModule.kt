package expo.modules.crawlyalerts

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.util.concurrent.TimeUnit

/**
 * My Nodes alerts. The app hands over the watched nodes and the server URL; a WorkManager job
 * checks them every 30 minutes (only with network) and posts a local notification when a node
 * goes down or comes back. No push service, no Google Play services: works on F-Droid builds.
 */
class CrawlyAlertsModule : Module() {
  private val context: Context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()

  override fun definition() = ModuleDefinition {
    Name("CrawlyAlerts")

    AsyncFunction("configure") { enabled: Boolean, baseUrl: String, nodesJson: String ->
      val ctx = context.applicationContext
      AlertStore(ctx).save(enabled, baseUrl, nodesJson)
      val wm = WorkManager.getInstance(ctx)
      if (enabled && AlertStore(ctx).nodes().isNotEmpty()) {
        val request = PeriodicWorkRequestBuilder<NodeCheckWorker>(30, TimeUnit.MINUTES)
          .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
          .build()
        wm.enqueueUniquePeriodicWork(NodeCheckWorker.UNIQUE_NAME, ExistingPeriodicWorkPolicy.UPDATE, request)
      } else {
        wm.cancelUniqueWork(NodeCheckWorker.UNIQUE_NAME)
      }
      true
    }

    AsyncFunction("checkNow") {
      val request = OneTimeWorkRequestBuilder<NodeCheckWorker>()
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()
      WorkManager.getInstance(context.applicationContext).enqueue(request)
      true
    }

    AsyncFunction("hasPermission") {
      granted(context)
    }

    AsyncFunction("requestPermission") {
      if (granted(context)) return@AsyncFunction true
      val activity = appContext.currentActivity ?: return@AsyncFunction false
      ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 4711)
      // The answer arrives later; the app asks hasPermission() again when it comes back to the screen.
      false
    }
  }

  private fun granted(ctx: Context): Boolean =
    Build.VERSION.SDK_INT < 33 ||
      ContextCompat.checkSelfPermission(ctx, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
}
