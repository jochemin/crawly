import AsyncStorage from '@react-native-async-storage/async-storage';
import { configureAlerts } from '../../modules/crawly-alerts';
import { API_BASE_URL } from './api';

// My Nodes alerts: on/off switch (stored on the phone) and syncing the watched nodes to the
// native background check (modules/crawly-alerts). Nothing leaves the phone except the
// requests to the Crawly API that the app already makes.
const KEY = 'crawly.alerts.enabled.v1';

export const getAlertsEnabled = async () => {
    try {
        return (await AsyncStorage.getItem(KEY)) === '1';
    } catch {
        return false;
    }
};

export const setAlertsEnabled = async (enabled, favorites) => {
    try {
        await AsyncStorage.setItem(KEY, enabled ? '1' : '0');
    } catch {
        // keep going: the native side still gets the new setting
    }
    return syncAlerts(favorites, enabled);
};

/** Hand the current favourites to the background check. */
export const syncAlerts = async (favorites, enabled) => {
    const on = enabled ?? (await getAlertsEnabled());
    try {
        return await configureAlerts({ enabled: on, baseUrl: API_BASE_URL, nodes: favorites || [] });
    } catch (error) {
        console.warn('Could not configure alerts:', error);
        return false;
    }
};
