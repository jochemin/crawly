// JS side of the local Expo module "CrawlyAlerts" (Android only).
// Without the native module (iOS, web, Expo Go) every call is a harmless no-op.
import { Platform } from 'react-native';
import { requireOptionalNativeModule } from 'expo-modules-core';

const Native = Platform.OS === 'android' ? requireOptionalNativeModule('CrawlyAlerts') : null;

export const alertsAvailable = () => Native != null;

/** Save the watched nodes and (re)schedule the background check; enabled=false cancels it. */
export async function configureAlerts({ enabled, baseUrl, nodes }) {
  if (!Native) return false;
  const list = (nodes || []).map((n) => ({ address: n.address, label: n.label || '' }));
  return Native.configure(Boolean(enabled), String(baseUrl), JSON.stringify(list));
}

/** Android 13+ asks the user for permission to show notifications; older versions always allow. */
export async function requestNotificationPermission() {
  if (!Native) return false;
  return Native.requestPermission();
}

export async function hasNotificationPermission() {
  if (!Native) return false;
  return Native.hasPermission();
}

/** Run one check now (for the "Test" button); resolves when it has been queued. */
export async function checkNow() {
  if (!Native) return false;
  return Native.checkNow();
}
