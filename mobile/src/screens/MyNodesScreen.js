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
import { fetchNodeDetails, fetchNodeV2 } from '../services/api';
import { useFavorites } from '../services/FavoritesContext';
import { timeAgo } from '../utils/format';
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

const UPTIME_BAR_COUNT = 7;
const UPTIME_BAR_HEIGHT = 22;

// Mini bar strip: one bar per day for the last 7 days, filled by success ratio.
const MiniUptimeBars = ({ daily }) => {
    const lastDays = Array.isArray(daily) ? daily.slice(-UPTIME_BAR_COUNT) : [];
    return (
        <View style={styles.barsRow} accessibilityLabel="Uptime for the last 7 days">
            {Array.from({ length: UPTIME_BAR_COUNT }).map((_, index) => {
                const day = lastDays[index];
                const ok = day && typeof day.ok === 'number' ? day.ok : 0;
                const fail = day && typeof day.fail === 'number' ? day.fail : 0;
                const total = ok + fail;
                const ratio = total > 0 ? ok / total : null;
                const fillColor = ratio === null
                    ? colors.border
                    : ratio >= 0.99
                        ? colors.success
                        : ratio >= 0.5
                            ? colors.warning
                            : colors.danger;
                const fillHeight = ratio === null
                    ? 0
                    : Math.max(3, Math.round(ratio * UPTIME_BAR_HEIGHT));
                return (
                    <View key={index} style={styles.barSlot}>
                        <View
                            style={[
                                styles.barFill,
                                { height: fillHeight, backgroundColor: fillColor },
                            ]}
                        />
                    </View>
                );
            })}
        </View>
    );
};

const uptimeLabel = (uptime) => {
    if (!uptime || typeof uptime.uptime_7d !== 'number') return '7d uptime n/a';
    const pct = uptime.uptime_7d.toLocaleString(undefined, {
        minimumFractionDigits: 1,
        maximumFractionDigits: 1,
    });
    return `7d uptime ${pct}%`;
};

const clientLabel = (node) => {
    if (node && node.client) {
        return node.version ? `${node.client} ${node.version}` : String(node.client);
    }
    return softwareLabel(node && node.soft);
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
                    const node = await fetchNodeV2(favorite.address);
                    return [favorite.address, { node }];
                } catch (v2Error) {
                    console.warn('Node v2 fetch failed, falling back to v1:', v2Error);
                    try {
                        const node = await fetchNodeDetails(favorite.address);
                        return [favorite.address, { node }];
                    } catch (error) {
                        if (error && error.status === 404) {
                            return [favorite.address, { notFound: true }];
                        }
                        return [favorite.address, { failed: true }];
                    }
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
                        {clientLabel(node)}
                    </Text>
                    <Text style={styles.lastSeen}>{lastSeen}</Text>
                    {node ? (
                        <View style={styles.uptimeRow}>
                            <Text style={styles.uptimeText}>
                                {uptimeLabel(node.uptime)}
                            </Text>
                            <MiniUptimeBars daily={node.uptime && node.uptime.daily} />
                        </View>
                    ) : null}
                </TouchableOpacity>
                <TouchableOpacity
                    style={styles.checkButton}
                    onPress={() => navigation.navigate('CheckNode', {
                        address: item.address,
                        port: node && node.port != null ? node.port : undefined,
                    })}
                    accessibilityRole="button"
                    accessibilityLabel={`Check ${item.label || item.address} now`}
                    hitSlop={8}
                >
                    <Ionicons name="pulse-outline" size={22} color={colors.info} />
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
                    <Text style={styles.emptyText}>
                        My Nodes keeps the nodes you star in one place, so you can
                        follow their status and uptime. Star a node from the app,
                        or check one now by address.
                    </Text>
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
    uptimeRow: {
        flexDirection: 'row',
        alignItems: 'center',
        justifyContent: 'space-between',
        marginTop: spacing.sm,
    },
    uptimeText: {
        ...typography.caption,
        color: colors.textSecondary,
        marginRight: spacing.sm,
    },
    barsRow: {
        flexDirection: 'row',
        alignItems: 'flex-end',
        gap: spacing.xs,
    },
    barSlot: {
        width: 6,
        height: UPTIME_BAR_HEIGHT,
        justifyContent: 'flex-end',
        backgroundColor: colors.surfaceAlt,
        borderRadius: 2,
        overflow: 'hidden',
    },
    barFill: {
        width: '100%',
        borderRadius: 2,
    },
    checkButton: {
        width: 44,
        height: 44,
        alignItems: 'center',
        justifyContent: 'center',
        marginLeft: spacing.xs,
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