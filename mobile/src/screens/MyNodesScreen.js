import React, { useCallback, useEffect, useState } from 'react';
import {
    View,
    Text,
    StyleSheet,
    FlatList,
    ActivityIndicator,
    TouchableOpacity,
    Alert,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Ionicons } from '@expo/vector-icons';
import { useNavigation } from '@react-navigation/native';
import { fetchNodeDetails } from '../services/api';
import { useFavorites } from '../services/FavoritesContext';
import { colors, spacing, radius, typography, card } from '../theme';

const SOFTWARE_NAMES = {
    satoshi: 'Bitcoin Core',
    knots: 'Bitcoin Knots',
};

// "/Satoshi:30.0.0/" -> "Bitcoin Core 30.0.0"
const softwareLabel = (soft) => {
    if (typeof soft !== 'string' || soft.length === 0) return 'Unknown software';
    const match = soft.match(/^\/?([A-Za-z][A-Za-z0-9_-]*)(?::([^/]*))?\/?$/);
    if (!match) return soft;
    const name = SOFTWARE_NAMES[match[1].toLowerCase()] || match[1];
    const version = (match[2] || '').trim();
    return version ? `${name} ${version}` : name;
};

const timeAgo = (dateString) => {
    if (!dateString) return 'Unknown';
    const date = new Date(dateString);
    if (Number.isNaN(date.getTime())) return 'Unknown';
    const seconds = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
    if (seconds < 60) return 'just now';
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes} min ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours} h ago`;
    const days = Math.floor(hours / 24);
    if (days < 30) return `${days} d ago`;
    return `${Math.floor(days / 30)} mo ago`;
};

const STATUS = {
    online: { label: 'Online', color: colors.success },
    stale: { label: 'Stale', color: colors.warning },
    offline: { label: 'Offline / not found', color: colors.danger },
};

const computeStatus = (node) => {
    if (!node) return STATUS.offline;
    const detected = node.detected ? new Date(node.detected) : null;
    const ageHours = detected && !Number.isNaN(detected.getTime())
        ? (Date.now() - detected.getTime()) / 36e5
        : Infinity;
    if (node.incoming && detected && !Number.isNaN(detected.getTime()) && ageHours < 3) {
        return STATUS.online;
    }
    if (detected && !Number.isNaN(detected.getTime()) && ageHours >= 3 && ageHours < 48) {
        return STATUS.stale;
    }
    return STATUS.offline;
};

const MyNodesScreen = () => {
    const navigation = useNavigation();
    const { favorites, loaded, removeFavorite } = useFavorites();
    const [entries, setEntries] = useState({});
    const [loading, setLoading] = useState(true);
    const [refreshing, setRefreshing] = useState(false);

    const fetchAll = useCallback(async (isRefresh) => {
        if (isRefresh) {
            setRefreshing(true);
        } else {
            setLoading(true);
        }

        if (favorites.length === 0) {
            setEntries({});
            setLoading(false);
            setRefreshing(false);
            return;
        }

        const results = await Promise.all(
            favorites.map(async (favorite) => {
                try {
                    const node = await fetchNodeDetails(favorite.address);
                    return [favorite.address, { node }];
                } catch (error) {
                    if (error && error.status === 404) {
                        return [favorite.address, { notFound: true }];
                    }
                    return [favorite.address, { failed: true }];
                }
            })
        );

        setEntries(Object.fromEntries(results));
        setLoading(false);
        setRefreshing(false);
    }, [favorites]);

    useEffect(() => {
        fetchAll(false);
    }, [fetchAll]);

    const confirmRemove = useCallback((item) => {
        Alert.alert(
            'Remove from My Nodes?',
            `Remove ${item.label || item.address} from your nodes?`,
            [
                { text: 'Cancel', style: 'cancel' },
                {
                    text: 'Remove',
                    style: 'destructive',
                    onPress: () => {
                        removeFavorite(item.address).catch((error) => {
                            console.warn('Could not remove favorite:', error);
                        });
                    },
                },
            ]
        );
    }, [removeFavorite]);

    const renderItem = ({ item }) => {
        const entry = entries[item.address] || {};
        const node = entry.node || null;
        const status = entry.notFound || entry.failed || !node
            ? STATUS.offline
            : computeStatus(node);
        const lastSeen = node ? `last seen ${timeAgo(node.detected)}` : 'Not reachable';

        return (
            <View style={styles.item}>
                <TouchableOpacity
                    style={styles.itemMain}
                    onPress={() => navigation.navigate('NodeDetail', { address: item.address })}
                    onLongPress={() => confirmRemove(item)}
                    accessibilityRole="button"
                    accessibilityLabel={`Open node ${item.label || item.address}`}
                >
                    <View style={styles.itemHeader}>
                        <Text style={styles.label} numberOfLines={1}>
                            {item.label || item.address}
                        </Text>
                        <View style={styles.statusRow}>
                            <View style={[styles.dot, { backgroundColor: status.color }]} />
                            <Text style={[styles.statusText, { color: status.color }]}>
                                {status.label}
                            </Text>
                        </View>
                    </View>
                    <Text style={styles.address} numberOfLines={1}>{item.address}</Text>
                    <Text style={styles.software} numberOfLines={1}>
                        {softwareLabel(node && node.soft)}
                    </Text>
                    <Text style={styles.lastSeen}>{lastSeen}</Text>
                </TouchableOpacity>
                <TouchableOpacity
                    style={styles.trashButton}
                    onPress={() => confirmRemove(item)}
                    accessibilityRole="button"
                    accessibilityLabel={`Remove ${item.address} from My Nodes`}
                    hitSlop={8}
                >
                    <Ionicons name="trash-outline" size={22} color={colors.danger} />
                </TouchableOpacity>
            </View>
        );
    };

    if (!loaded) {
        return (
            <View style={styles.center}>
                <ActivityIndicator size="large" color={colors.accent} />
            </View>
        );
    }

    if (favorites.length === 0) {
        return (
            <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
                <View style={styles.emptyContainer}>
                    <Ionicons name="star-outline" size={48} color={colors.textMuted} />
                    <Text style={styles.emptyTitle}>No nodes yet</Text>
                    <Text style={styles.emptyText}>Star a node to follow it here</Text>
                    <TouchableOpacity
                        style={styles.emptyButton}
                        onPress={() => navigation.navigate('CheckNode')}
                        accessibilityRole="button"
                        accessibilityLabel="Go to Check Node"
                    >
                        <Text style={styles.emptyButtonText}>Check a Node</Text>
                    </TouchableOpacity>
                </View>
            </SafeAreaView>
        );
    }

    if (loading && !refreshing) {
        return (
            <View style={styles.center}>
                <ActivityIndicator size="large" color={colors.accent} />
            </View>
        );
    }

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <FlatList
                data={favorites}
                keyExtractor={(item) => item.address}
                renderItem={renderItem}
                refreshing={refreshing}
                onRefresh={() => fetchAll(true)}
                contentContainerStyle={styles.listContent}
                ItemSeparatorComponent={() => <View style={styles.separator} />}
            />
        </SafeAreaView>
    );
};

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: colors.bg,
    },
    center: {
        flex: 1,
        justifyContent: 'center',
        alignItems: 'center',
        backgroundColor: colors.bg,
    },
    listContent: {
        padding: spacing.lg,
        paddingBottom: spacing.xxl,
    },
    item: {
        flexDirection: 'row',
        alignItems: 'center',
        ...card,
    },
    itemMain: {
        flex: 1,
        paddingRight: spacing.sm,
    },
    itemHeader: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'center',
        marginBottom: spacing.xs,
    },
    label: {
        ...typography.h3,
        color: colors.text,
        flex: 1,
        marginRight: spacing.sm,
    },
    statusRow: {
        flexDirection: 'row',
        alignItems: 'center',
        gap: spacing.xs,
    },
    dot: {
        width: 10,
        height: 10,
        borderRadius: radius.pill,
    },
    statusText: {
        ...typography.caption,
        fontWeight: '700',
    },
    address: {
        ...typography.body,
        color: colors.textSecondary,
        marginBottom: spacing.xs,
    },
    software: {
        ...typography.body,
        color: colors.text,
        marginBottom: spacing.xs,
    },
    lastSeen: {
        ...typography.caption,
        color: colors.textMuted,
    },
    trashButton: {
        width: 44,
        height: 44,
        alignItems: 'center',
        justifyContent: 'center',
        marginLeft: spacing.sm,
    },
    separator: {
        height: spacing.md,
    },
    emptyContainer: {
        flex: 1,
        justifyContent: 'center',
        alignItems: 'center',
        padding: spacing.xl,
    },
    emptyTitle: {
        ...typography.h2,
        color: colors.text,
        marginTop: spacing.lg,
        marginBottom: spacing.xs,
    },
    emptyText: {
        ...typography.body,
        color: colors.textSecondary,
        textAlign: 'center',
        marginBottom: spacing.xl,
    },
    emptyButton: {
        minHeight: 44,
        justifyContent: 'center',
        alignItems: 'center',
        backgroundColor: colors.accent,
        borderRadius: radius.md,
        paddingHorizontal: spacing.xl,
    },
    emptyButtonText: {
        ...typography.h3,
        color: colors.accentText,
    },
});

export default MyNodesScreen;