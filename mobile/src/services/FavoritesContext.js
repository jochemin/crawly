import React, { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import {
    getFavorites,
    addFavorite,
    removeFavorite,
    subscribeToFavorites,
} from './favorites';

const FavoritesContext = createContext(null);

export const FavoritesProvider = ({ children }) => {
    const [favorites, setFavorites] = useState([]);
    const [loaded, setLoaded] = useState(false);

    useEffect(() => {
        let active = true;
        getFavorites().then((list) => {
            if (!active) return;
            setFavorites(list);
            setLoaded(true);
        });
        const unsubscribe = subscribeToFavorites((list) => {
            if (!active) return;
            setFavorites(list);
            setLoaded(true);
        });
        return () => {
            active = false;
            unsubscribe();
        };
    }, []);

    const isFavorite = useCallback(
        (address) => favorites.some((favorite) => favorite.address === address),
        [favorites]
    );

    const value = useMemo(
        () => ({ favorites, loaded, isFavorite, addFavorite, removeFavorite }),
        [favorites, loaded, isFavorite]
    );

    return <FavoritesContext.Provider value={value}>{children}</FavoritesContext.Provider>;
};

export const useFavorites = () => {
    const context = useContext(FavoritesContext);
    if (!context) {
        throw new Error('useFavorites must be used within a FavoritesProvider');
    }
    return context;
};