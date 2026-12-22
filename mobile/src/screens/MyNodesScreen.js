import React, { useCallback, useEffect, useState, useMemo } from 'react';
import {
    View,
    Text,
    StyleSheet,
    FlatList,
    ActivityIndicator,
    TouchableOpacity,
    Alert,
    Switch,
    AppState,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Ionicons, MaterialCommunityIcons } from '@expo/vector-icons';
import { useNavigation } from '@react-navigation/native';
import { fetchNodeDetails, fetchNodeV2 } from '../services/api';
import { useFavorites } from '../services/FavoritesContext';
import { formatPct, timeAgo } from '../utils/format';
import { useTheme } from '../theme';
import { getAlertsEnabled, setAlertsEnabled } from '../services/alerts';
import {
    alertsAvailable,
    hasNotificationPermission,
    requestNotificationPermission,
} from '../../modules/crawly-alerts';

// Switch for background alerts. Shown only where the native module exists (Android builds).
const AlertsCard = ({ favorites, styles, theme }) => {
    const [enabled, setEnabled] = useState(false);
    const [permission, setPermission] = useState(true);

    const refresh = useCallback(async () => {
        setEnabled(await getAlertsEnabled());
        setPermission(await hasNotificationPermission());
    }, []);

    useEffect(() => {
        refresh();
        const sub = AppState.addEventListener('change', (s) => {
            if (s === 'active') refresh();
        });
        return () => sub.remove();
    }, [refresh]);

    if (!alertsAvailable()) return null;

    const toggle = async (value) => {
        setEnabled(value);
        if (value && !(await hasNotificationPermission())) {
            await requestNotificationPermission();
        }
        await setAlertsEnabled(value, favorites);
        setPermission(await hasNotificationPermission());
    };

    return (
        <View style={styles.alertsCard}>
            <View style={styles.alertsRow}>
                <View style={styles.alertsTextWrap}>
                    <Text style={styles.alertsTitle}>Alert me when a node goes down</Text>
                    <Text style={styles.alertsText}>
                        Your phone checks your starred nodes about every 30 minutes and notifies you
                        when one stops accepting connections or comes back.
                    </Text>
                </View>
                <Switch
                    value={enabled}
                    onValueChange={toggle}
                    trackColor={{ true: theme.colors.signal, false: theme.colors.line }}
                    accessibilityLabel="Alert me when a node goes down"
                />
            </View>
            {enabled && !permission && (
                <Text style={styles.alertsWarn}>
                    Notifications are turned off for Crawly. Allow them in the phone settings to get alerts.
                </Text>
            )}
        </View>
    );
};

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

const NETWORK_TILES = {
    ipv4: { icon: 'ip-network', netKey: 'ipv4' },
    ipv6: { icon: 'ip-network-outline', netKey: 'ipv6' },
    onionv3: { icon: 'incognito', netKey: 'onion' },
    i2p: { icon: 'vector-polyline', netKey: 'i2p' },
    cjdns: { icon: 'hexagon-multiple-outline', netKey: 'cjdns' },
};

const STATUS = {
    online: { label: 'Online', colorKey: 'up' },
    stale: { label: 'Stale', colorKey: 'warn' },
    offline: { label: 'Offline / not found', colorKey: 'down' },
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
const MiniUptimeBars = ({ daily, theme }) => {
    const styles = useMemo(() => makeStyles(theme), [theme]);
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
                    ? theme.colors.line
                    : ratio >= 0.99
                        ? theme.colors.up
                        : ratio >= 0.5
                            ? theme.colors.warn
                            : theme.colors.down;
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
    return `7d uptime ${formatPct(uptime.uptime_7d)}`;
};

const clientLabel = (node) => {
    if (node && node.client) {
        return node.version ? `${node.client} ${node.version}` : String(node.client);
    }
    return softwareLabel(node && node.soft);
};

const MyNodesScreen = () => {
    const navigation = useNavigation();
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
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
        const statusColor = theme.colors[status.colorKey] || theme.colors.ink2;
        const lastSeen = node ? `last seen ${timeAgo(node.detected)}` : 'Not reachable';

        const tile = NETWORK_TILES[node && node.network] || null;
        const netColor = tile && theme.colors.net[tile.netKey]
            ? theme.colors.net[tile.netKey]
            : theme.colors.ink2;

        return (
            <View style={styles.item}>
                <View style={[styles.tile, { backgroundColor: `${netColor}1F` }]}>
                    {tile ? (
                        <MaterialCommunityIcons name={tile.icon} size={20} color={netColor} />
                    ) : (
                        <MaterialCommunityIcons name="ip-network-outline" size={20} color={netColor} />
                    )}
                </View>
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
                            <View style={[styles.dot, { backgroundColor: statusColor }]} />
                            <Text style={[styles.statusText, { color: statusColor }]}>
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
                        <View style={styles.uptimeBlock}>
                            <Text style={styles.uptimeText}>
                                {uptimeLabel(node.uptime)}
                            </Text>
                            <MiniUptimeBars daily={node.uptime && node.uptime.daily} theme={theme} />
                        </View>
                    ) : null}
                </TouchableOpacity>
                <View style={styles.actions}>
                    <TouchableOpacity
                        style={styles.checkChip}
                        onPress={() => navigation.navigate('CheckNode', {
                            address: item.address,
                            port: node && node.port != null ? node.port : undefined,
                        })}
                        accessibilityRole="button"
                        accessibilityLabel={`Check ${item.label || item.address} now`}
                        hitSlop={{ top: 4, bottom: 4, left: 6, right: 6 }}
                    >
                        <Text style={styles.checkChipText}>Check now</Text>
                    </TouchableOpacity>
                    <TouchableOpacity
                        style={styles.trashButton}
                        onPress={() => confirmRemove(item)}
                        accessibilityRole="button"
                        accessibilityLabel={`Remove ${item.address} from My Nodes`}
                        hitSlop={8}
                    >
                        <Ionicons name="trash-outline" size={22} color={theme.colors.down} />
                    </TouchableOpacity>
                </View>
            </View>
        );
    };

    if (!loaded) {
        return (
            <View style={styles.center}>
                <ActivityIndicator size="large" color={theme.colors.signal} />
            </View>
        );
    }

    if (favorites.length === 0) {
        return (
            <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
                <View style={styles.emptyContainer}>
                    <Ionicons name="star-outline" size={48} color={theme.colors.ink2} />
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
                        accessibilityLabel="Check a node"
                    >
                        <Text style={styles.emptyButtonText}>Check a node</Text>
                    </TouchableOpacity>
                </View>
            </SafeAreaView>
        );
    }

    if (loading && !refreshing) {
        return (
            <View style={styles.center}>
                <ActivityIndicator size="large" color={theme.colors.signal} />
            </View>
        );
    }

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <AlertsCard favorites={favorites} styles={styles} theme={theme} />
            <FlatList
                style={styles.group}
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

const makeStyles = (theme) =>
    StyleSheet.create({
        alertsCard: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.list,
            padding: theme.spacing.md,
            marginHorizontal: theme.spacing.lg,
            marginTop: theme.spacing.md,
            marginBottom: theme.spacing.md,
        },
        alertsRow: { flexDirection: 'row', alignItems: 'center' },
        alertsTextWrap: { flex: 1, marginRight: theme.spacing.md },
        alertsTitle: { ...theme.typography.body, color: theme.colors.ink, fontWeight: '600' },
        alertsText: { ...theme.typography.label, color: theme.colors.ink2, marginTop: theme.spacing.xs },
        alertsWarn: { ...theme.typography.label, color: theme.colors.down, marginTop: theme.spacing.sm },
        container: {
            flex: 1,
            backgroundColor: theme.colors.paper,
        },
        center: {
            flex: 1,
            justifyContent: 'center',
            alignItems: 'center',
            backgroundColor: theme.colors.paper,
        },
        group: {
            flex: 1,
            marginHorizontal: theme.spacing.lg,
            marginBottom: theme.spacing.lg,
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.list,
            overflow: 'hidden',
        },
        listContent: {
            paddingTop: theme.spacing.lg,
            paddingBottom: theme.spacing.lg,
        },
        item: {
            flexDirection: 'row',
            alignItems: 'center',
            paddingHorizontal: theme.spacing.md,
            paddingVertical: theme.spacing.md,
            gap: theme.spacing.md,
            minHeight: 56,
        },
        tile: {
            width: 36,
            height: 36,
            borderRadius: theme.radius.tile,
            alignItems: 'center',
            justifyContent: 'center',
        },
        itemMain: {
            flex: 1,
        },
        itemHeader: {
            flexDirection: 'row',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginBottom: theme.spacing.xs,
            gap: theme.spacing.sm,
        },
        label: {
            fontFamily: theme.fonts.semibold,
            fontSize: 15,
            lineHeight: 20,
            color: theme.colors.ink,
            flex: 1,
        },
        statusRow: {
            flexDirection: 'row',
            alignItems: 'center',
            gap: theme.spacing.xs,
        },
        dot: {
            width: 8,
            height: 8,
            borderRadius: 4,
        },
        statusText: {
            ...theme.typography.label,
        },
        address: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginBottom: 2,
        },
        software: {
            ...theme.typography.label,
            color: theme.colors.ink,
            marginBottom: 2,
        },
        lastSeen: {
            ...theme.typography.label,
            color: theme.colors.ink2,
        },
        uptimeBlock: {
            marginTop: theme.spacing.sm,
            gap: theme.spacing.xs,
        },
        uptimeText: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            fontVariant: ['tabular-nums'],
        },
        barsRow: {
            flexDirection: 'row',
            alignItems: 'flex-end',
            gap: theme.spacing.xs,
        },
        barSlot: {
            width: 6,
            height: UPTIME_BAR_HEIGHT,
            justifyContent: 'flex-end',
            backgroundColor: theme.colors.line,
            borderRadius: 2,
            overflow: 'hidden',
        },
        barFill: {
            width: '100%',
            borderRadius: 2,
        },
        actions: {
            alignItems: 'center',
            gap: theme.spacing.xs,
        },
        checkChip: {
            minHeight: 36,
            justifyContent: 'center',
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.md,
        },
        checkChipText: {
            ...theme.typography.label,
            color: theme.colors.ink,
        },
        trashButton: {
            width: 44,
            height: 44,
            alignItems: 'center',
            justifyContent: 'center',
        },
        separator: {
            height: 1,
            backgroundColor: theme.colors.line,
        },
        emptyContainer: {
            flex: 1,
            justifyContent: 'center',
            alignItems: 'center',
            padding: theme.spacing.xl,
        },
        emptyTitle: {
            ...theme.typography.section,
            color: theme.colors.ink,
            marginTop: theme.spacing.lg,
            marginBottom: theme.spacing.xs,
        },
        emptyText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            textAlign: 'center',
            marginBottom: theme.spacing.xl,
        },
        emptyButton: {
            minHeight: 44,
            justifyContent: 'center',
            alignItems: 'center',
            backgroundColor: theme.colors.signal,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.xl,
        },
        emptyButtonText: {
            fontFamily: theme.fonts.semibold,
            fontSize: 15,
            lineHeight: 20,
            color: theme.colors.onSignal,
        },
    });

export default MyNodesScreen;