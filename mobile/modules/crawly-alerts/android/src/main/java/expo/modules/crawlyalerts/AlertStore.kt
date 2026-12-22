package expo.modules.crawlyalerts

import android.content.Context
import org.json.JSONArray

data class WatchedNode(val address: String, val label: String)

/** Settings and last known state per node, in the app's private SharedPreferences. */
class AlertStore(context: Context) {
  private val prefs = context.getSharedPreferences("crawly_alerts", Context.MODE_PRIVATE)

  fun save(enabled: Boolean, baseUrl: String, nodesJson: String) {
    val keep = nodes(nodesJson).map { it.address }.toSet()
    val editor = prefs.edit()
      .putBoolean("enabled", enabled)
      .putString("baseUrl", baseUrl.trimEnd('/'))
      .putString("nodes", nodesJson)
    // Forget the state of nodes that are no longer watched.
    for (key in prefs.all.keys) {
      if (key.startsWith("state:") && key.removePrefix("state:") !in keep) editor.remove(key)
    }
    editor.apply()
  }

  val enabled: Boolean get() = prefs.getBoolean("enabled", false)
  val baseUrl: String get() = prefs.getString("baseUrl", "") ?: ""

  fun nodes(json: String? = prefs.getString("nodes", "[]")): List<WatchedNode> = try {
    val arr = JSONArray(json ?: "[]")
    (0 until arr.length()).mapNotNull { i ->
      val o = arr.optJSONObject(i) ?: return@mapNotNull null
      val address = o.optString("address", "")
      if (address.isEmpty()) null else WatchedNode(address, o.optString("label", ""))
    }
  } catch (e: Exception) {
    emptyList()
  }

  /** "up", "down" or null if never seen. */
  fun state(address: String): String? = prefs.getString("state:$address", null)

  fun setState(address: String, state: String) {
    prefs.edit().putString("state:$address", state).apply()
  }
}
