import AsyncStorage from '@react-native-async-storage/async-storage';

const STORAGE_KEY = 'crawly.favorites.v1';

// In-memory copy of the favourites so repeated reads/writes avoid hitting
// storage. `null` means "not loaded yet".
let favoritesCache = null;
let loadPromise = null;
const listeners = new Set();

const sanitize = (value) => {
    if (!Array.isArray(value)) return [];
    const result = [];
    const seen = new Set();
    for (const entry of value) {
        if (!entry || typeof entry.address !== 'string' || entry.address.length === 0) {
            continue;
        }
        if (seen.has(entry.address)) continue;
        seen.add(entry.address);
        const favorite = { address: entry.address };
        if (typeof entry.label === 'string' && entry.label.trim().length > 0) {
            favorite.label = entry.label.trim();
        }
        result.push(favorite);
    }
    return result;
};

const notify = () => {
    const snapshot = favoritesCache ? [...favoritesCache] : [];
    listeners.forEach((listener) => {
        try {
            listener(snapshot);
        } catch (error) {
            console.warn('Favorites listener failed:', error);
        }
    });
};

const load = () => {
    if (favoritesCache) return Promise.resolve(favoritesCache);
    if (loadPromise) return loadPromise;
    loadPromise = AsyncStorage.getItem(STORAGE_KEY)
        .then((raw) => {
            favoritesCache = raw ? sanitize(JSON.parse(raw)) : [];
            return favoritesCache;
        })
        .catch((error) => {
            console.warn('Could not load favorites:', error);
            favoritesCache = [];
            return favoritesCache;
        })
        .finally(() => {
            loadPromise = null;
        });
    return loadPromise;
};

const persist = async (next) => {
    favoritesCache = next;
    notify();
    try {
        await AsyncStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch (error) {
        console.warn('Could not save favorites:', error);
    }
};

export const getFavorites = async () => load();

export const addFavorite = async (address, label) => {
    const trimmedAddress = typeof address === 'string' ? address.trim() : '';
    if (!trimmedAddress) return;
    const nextLabel = typeof label === 'string' ? label.trim() : '';
    const current = await load();
    const index = current.findIndex((favorite) => favorite.address === trimmedAddress);
    if (index === -1) {
        const entry = { address: trimmedAddress };
        if (nextLabel) entry.label = nextLabel;
        await persist([...current, entry]);
    } else if (nextLabel && current[index].label !== nextLabel) {
        const next = current.slice();
        next[index] = { ...next[index], label: nextLabel };
        await persist(next);
    }
};

export const removeFavorite = async (address) => {
    const trimmedAddress = typeof address === 'string' ? address.trim() : '';
    if (!trimmedAddress) return;
    const current = await load();
    if (!current.some((favorite) => favorite.address === trimmedAddress)) return;
    await persist(current.filter((favorite) => favorite.address !== trimmedAddress));
};

export const isFavorite = async (address) => {
    const current = await load();
    return current.some((favorite) => favorite.address === address);
};

export const subscribeToFavorites = (listener) => {
    listeners.add(listener);
    return () => {
        listeners.delete(listener);
    };
};