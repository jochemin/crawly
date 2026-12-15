import React, { useMemo } from 'react';
import { View, Text, StyleSheet, Share, TouchableOpacity } from 'react-native';
import { Ionicons } from '@expo/vector-icons';
import { formatPct, parseSoft } from '../utils/format';
import { useFavorites } from '../services/FavoritesContext';
import { useTheme } from '../theme';

const NETWORK_META = {
    ipv4: { label: 'IPv4', netKey: 'ipv4' },
    ipv6: { label: 'IPv6', netKey: 'ipv6' },
    onionv3: { label: 'Tor', netKey: 'onion' },
    i2p: { label: 'I2P', netKey: 'i2p' },
    cjdns: { label: 'CJDNS', netKey: 'cjdns' },
};

const flagFromCode = (code) => {
    if (typeof code !== 'string' || !/^[A-Za-z]{2}$/.test(code)) return null;
    return String.fromCodePoint(
        ...code.toUpperCase().split('').map((char) => 0x1f1e6 + char.charCodeAt(0) - 65)
    );
};

const countryName = (code) => {
    if (typeof code !== 'string' || code.length === 0) return null;
    try {
        if (typeof Intl !== 'undefined' && typeof Intl.DisplayNames === 'function') {
            const name = new Intl.DisplayNames(['en'], { type: 'region' }).of(code);
            if (name) return name;
        }
    } catch (err) {
        console.warn('Intl.DisplayNames unavailable, using ISO code instead');
    }
    return code;
};

const buildCapabilities = (services) => {
    const chips = [];
    if (!Array.isArray(services)) return chips;
    if (services.includes('NETWORK')) chips.push('Full archive');
    if (services.includes('NETWORK_LIMITED') && !services.includes('NETWORK')) chips.push('Pruned');
    if (services.includes('WITNESS')) chips.push('SegWit');
    if (services.includes('COMPACT_FILTERS')) chips.push('Compact filters (BIP157)');
    if (services.includes('P2P_V2')) chips.push('Encrypted transport v2 (BIP324)');
    if (services.includes('BLOOM')) chips.push('Bloom');
    return chips;
};

const relativeTime = (dateString) => {
    if (!dateString) return null;
    const date = new Date(dateString);
    if (Number.isNaN(date.getTime())) return null;
    const seconds = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
    if (seconds < 60) return 'just now';
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes} min ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours} h ago`;
    const days = Math.floor(hours / 24);
    if (days < 30) return `${days} d ago`;
    const months = Math.floor(days / 30);
    if (months < 12) return `${months} mo ago`;
    return `${Math.floor(days / 365)} y ago`;
};

// Up when all checks ok, warn when mixed, down when only failures, neutral with no data
const uptimeBarColor = (day, colors) => {
    const ok = typeof day.ok === 'number' ? day.ok : 0;
    const fail = typeof day.fail === 'number' ? day.fail : 0;
    if (ok > 0 && fail > 0) return colors.warn;
    if (ok > 0) return colors.up;
    if (fail > 0) return colors.down;
    return colors.line;
};

const absoluteDate = (dateString) => {
    if (!dateString) return null;
    const date = new Date(dateString);
    if (Number.isNaN(date.getTime())) return null;
    return date.toLocaleString();
};

const buildShareText = (node) => {
    const meta = NETWORK_META[node.network] || { label: node.network || 'Unknown network' };
    const lines = [`${meta.label} node ${node.address}`];
    const soft = parseSoft(node.soft);
    if (soft) lines.push(soft);
    lines.push(node.incoming ? 'Reachable' : 'Not reachable');
    const city = node.city || countryName(node.country);
    if (city) lines.push(`Location: ${city}`);
    if (typeof node.start_height === 'number') {
        lines.push(`Reported height: ${node.start_height.toLocaleString()}`);
    }
    return lines.join('\n');
};

const NodeCard = ({ node }) => {
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
    const { isFavorite, addFavorite, removeFavorite } = useFavorites();

    if (!node) return null;

    const isFav = isFavorite(node.address);

    const handleToggleFavorite = async () => {
        try {
            if (isFav) {
                await removeFavorite(node.address);
            } else {
                await addFavorite(node.address);
            }
        } catch (error) {
            console.warn('Could not update favorite:', error);
        }
    };

    const meta = NETWORK_META[node.network] || { label: node.network || 'Unknown' };
    const metaColor = meta.netKey ? theme.colors.net[meta.netKey] : theme.colors.ink2;
    const soft = parseSoft(node.soft);
    const capabilities = buildCapabilities(node.services);
    const isPublicIp = node.network === 'ipv4' || node.network === 'ipv6';
    const flag = isPublicIp ? flagFromCode(node.country) : null;
    const locationText = [node.city, isPublicIp ? countryName(node.country) : null].filter(Boolean).join(', ');

    const firstSeen = node.first_seen || node.added;
    const lastSeen = node.last_seen || node.detected;
    const clientLine = [node.client, node.version].filter(Boolean).join(' ');

    const uptime = node.uptime || null;
    const daily = uptime && Array.isArray(uptime.daily) ? uptime.daily : [];
    const upDays = daily.filter((day) => (day.ok || 0) > 0 && (day.fail || 0) === 0).length;
    const mixedDays = daily.filter((day) => (day.ok || 0) > 0 && (day.fail || 0) > 0).length;
    const downDays = daily.filter((day) => (day.ok || 0) === 0 && (day.fail || 0) > 0).length;
    const noDataDays = daily.length - upDays - mixedDays - downDays;
    const uptimeLabel = `Uptime over the last ${daily.length} days: ${upDays} fully up, ${mixedDays} mixed, ${downDays} down, ${noDataDays} without data`;

    const handleShare = async () => {
        try {
            await Share.share({ message: buildShareText(node) });
        } catch (error) {
            console.warn('Share failed:', error);
        }
    };

    return (
        <View style={styles.card}>
            <View style={styles.headerRow}>
                <TouchableOpacity
                    style={styles.favoriteButton}
                    onPress={handleToggleFavorite}
                    accessibilityRole="button"
                    accessibilityLabel={isFav ? 'Remove from My Nodes' : 'Add to My Nodes'}
                    hitSlop={8}
                >
                    <Ionicons
                        name={isFav ? 'star' : 'star-outline'}
                        size={24}
                        color={isFav ? theme.colors.signal : theme.colors.ink2}
                    />
                </TouchableOpacity>
                <Text style={styles.address} selectable>{node.address}</Text>
            </View>

            <View style={styles.badges}>
                <View style={[styles.badge, { borderColor: metaColor, backgroundColor: `${metaColor}1F` }]}>
                    <Text style={[styles.badgeText, { color: metaColor }]}>{meta.label}</Text>
                </View>
                <View
                    style={[
                        styles.badge,
                        node.incoming
                            ? { borderColor: theme.colors.up, backgroundColor: `${theme.colors.up}1F` }
                            : styles.badgeNeutral,
                    ]}
                >
                    <Text
                        style={[
                            styles.badgeText,
                            node.incoming ? { color: theme.colors.up } : styles.badgeTextNeutral,
                        ]}
                    >
                        {node.incoming ? 'Reachable' : 'Not reachable'}
                    </Text>
                </View>
                {node.hosting && (
                    <View style={styles.badge}>
                        <Text style={styles.badgeTextNeutral}>Cloud hosted</Text>
                    </View>
                )}
                {node.cluster && (
                    <View style={styles.badge}>
                        <Text style={styles.badgeTextNeutral}>
                            {`Part of a cluster of ${Number(node.cluster.nodes || 0).toLocaleString()} nodes (${node.cluster.prefix || 'unknown'})`}
                        </Text>
                    </View>
                )}
            </View>

            <Text style={styles.sectionTitle}>Software</Text>
            <Text style={styles.softwareName}>{soft || 'Unknown software'}</Text>
            {node.soft ? <Text style={styles.rawText}>{node.soft}</Text> : null}

            {capabilities.length > 0 && (
                <>
                    <Text style={styles.sectionTitle}>Capabilities</Text>
                    <View style={styles.chipRow}>
                        {capabilities.map((chip) => (
                            <View key={chip} style={styles.chip}>
                                <Text style={styles.chipText}>{chip}</Text>
                            </View>
                        ))}
                    </View>
                </>
            )}

            <Text style={styles.sectionTitle}>Location</Text>
            {isPublicIp ? (
                <View style={styles.group}>
                    <View style={styles.factRow}>
                        <Text style={styles.rowLabel}>Location</Text>
                        <Text style={styles.rowValueText}>
                            {flag ? `${flag}  ` : ''}
                            {locationText || 'Unknown location'}
                        </Text>
                    </View>
                    {(node.isp || node.asn) && (
                        <>
                            <View style={styles.separator} />
                            <View style={styles.factRow}>
                                <Text style={styles.rowLabel}>ISP</Text>
                                <Text style={styles.rowValueText}>
                                    {[node.asn ? `AS${node.asn}` : null, node.isp].filter(Boolean).join(' · ')}
                                </Text>
                            </View>
                        </>
                    )}
                </View>
            ) : (
                <Text style={styles.infoText}>Hidden service – location not available</Text>
            )}

            <Text style={styles.sectionTitle}>Activity</Text>
            <View style={styles.group}>
                {clientLine ? (
                    <>
                        <View style={styles.factRow}>
                            <Text style={styles.rowLabel}>Client</Text>
                            <Text style={styles.rowValueText}>{clientLine}</Text>
                        </View>
                        <View style={styles.separator} />
                    </>
                ) : null}
                <View style={styles.factRow}>
                    <Text style={styles.rowLabel}>First seen</Text>
                    <View style={styles.rowValue}>
                        <Text style={styles.rowValueText}>{relativeTime(firstSeen) || 'Unknown'}</Text>
                        {absoluteDate(firstSeen) && <Text style={styles.mutedText}>{absoluteDate(firstSeen)}</Text>}
                    </View>
                </View>
                <View style={styles.separator} />
                <View style={styles.factRow}>
                    <Text style={styles.rowLabel}>Last seen</Text>
                    <View style={styles.rowValue}>
                        <Text style={styles.rowValueText}>{relativeTime(lastSeen) || 'Unknown'}</Text>
                        {absoluteDate(lastSeen) && <Text style={styles.mutedText}>{absoluteDate(lastSeen)}</Text>}
                    </View>
                </View>
                <View style={styles.separator} />
                <View style={styles.factRow}>
                    <Text style={styles.rowLabel}>Reported height</Text>
                    <Text style={styles.rowValueText}>
                        {typeof node.start_height === 'number' ? node.start_height.toLocaleString() : 'Unknown'}
                    </Text>
                </View>
                <View style={styles.separator} />
                <View style={styles.factRow}>
                    <Text style={styles.rowLabel}>Protocol version</Text>
                    <Text style={styles.rowValueText}>
                        {typeof node.protocol_version === 'number' ? `v${node.protocol_version}` : 'Unknown'}
                    </Text>
                </View>
                <View style={styles.separator} />
                <View style={styles.factRow}>
                    <Text style={styles.rowLabel}>Reliability score</Text>
                    <Text style={styles.rowValueText}>
                        {typeof node.reliability_score === 'number' ? node.reliability_score : 'Unknown'}
                    </Text>
                </View>
            </View>

            {uptime && (
                <>
                    <Text style={styles.sectionTitle}>Uptime</Text>
                    <View style={styles.uptimeTiles}>
                        <View style={styles.uptimeTile}>
                            <Text style={styles.uptimeTileLabel}>24h</Text>
                            <Text style={styles.uptimeTileValue}>{formatPct(uptime.uptime_24h)}</Text>
                        </View>
                        <View style={styles.uptimeTile}>
                            <Text style={styles.uptimeTileLabel}>7d</Text>
                            <Text style={styles.uptimeTileValue}>{formatPct(uptime.uptime_7d)}</Text>
                        </View>
                        <View style={styles.uptimeTile}>
                            <Text style={styles.uptimeTileLabel}>30d</Text>
                            <Text style={styles.uptimeTileValue}>{formatPct(uptime.uptime_30d)}</Text>
                        </View>
                    </View>
                    {daily.length > 0 && (
                        <View
                            style={styles.uptimeStrip}
                            accessibilityRole="image"
                            accessibilityLabel={uptimeLabel}
                        >
                            {daily.map((day) => (
                                <View
                                    key={day.day}
                                    style={[styles.uptimeBar, { backgroundColor: uptimeBarColor(day, theme.colors) }]}
                                />
                            ))}
                        </View>
                    )}
                </>
            )}

            <TouchableOpacity
                style={styles.shareButton}
                onPress={handleShare}
                accessibilityRole="button"
                accessibilityLabel="Share node details"
            >
                <Text style={styles.shareButtonText}>Share</Text>
            </TouchableOpacity>
        </View>
    );
};

const makeStyles = (theme) =>
    StyleSheet.create({
        card: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.panel,
            padding: theme.spacing.lg,
        },
        headerRow: {
            flexDirection: 'row',
            alignItems: 'center',
            marginBottom: theme.spacing.md,
        },
        favoriteButton: {
            width: 44,
            height: 44,
            alignItems: 'center',
            justifyContent: 'center',
            marginRight: theme.spacing.sm,
        },
        address: {
            ...theme.typography.title,
            color: theme.colors.ink,
            flex: 1,
        },
        badges: {
            flexDirection: 'row',
            flexWrap: 'wrap',
            gap: theme.spacing.sm,
            marginBottom: theme.spacing.sm,
        },
        badge: {
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.md,
            paddingVertical: theme.spacing.xs,
        },
        badgeNeutral: {
            backgroundColor: theme.colors.surface,
            borderColor: theme.colors.line,
        },
        badgeText: {
            ...theme.typography.label,
        },
        badgeTextNeutral: {
            ...theme.typography.label,
            color: theme.colors.ink2,
        },
        sectionTitle: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginTop: theme.spacing.lg,
            marginBottom: theme.spacing.sm,
        },
        softwareName: {
            ...theme.typography.body,
            color: theme.colors.ink,
        },
        rawText: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginTop: theme.spacing.xs,
        },
        chipRow: {
            flexDirection: 'row',
            flexWrap: 'wrap',
            gap: theme.spacing.sm,
        },
        chip: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.md,
            paddingVertical: theme.spacing.xs,
        },
        chipText: {
            ...theme.typography.label,
            color: theme.colors.ink2,
        },
        infoText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
        },
        group: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.list,
            overflow: 'hidden',
        },
        factRow: {
            minHeight: 56,
            flexDirection: 'row',
            justifyContent: 'space-between',
            alignItems: 'flex-start',
            paddingHorizontal: theme.spacing.md,
            paddingVertical: theme.spacing.md,
            gap: theme.spacing.md,
        },
        separator: {
            height: 1,
            backgroundColor: theme.colors.line,
        },
        rowLabel: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            flex: 1,
            marginRight: theme.spacing.md,
        },
        rowValue: {
            alignItems: 'flex-end',
            flex: 1.5,
        },
        rowValueText: {
            ...theme.typography.body,
            color: theme.colors.ink,
            textAlign: 'right',
            flex: 1.5,
        },
        mutedText: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginTop: theme.spacing.xs,
            textAlign: 'right',
        },
        uptimeTiles: {
            flexDirection: 'row',
            gap: theme.spacing.sm,
        },
        uptimeTile: {
            flex: 1,
            backgroundColor: theme.colors.paper,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.tile,
            paddingVertical: theme.spacing.md,
            alignItems: 'center',
        },
        uptimeTileLabel: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginBottom: theme.spacing.xs,
        },
        uptimeTileValue: {
            ...theme.typography.figure,
            color: theme.colors.ink,
        },
        uptimeStrip: {
            flexDirection: 'row',
            gap: theme.spacing.xs,
            marginTop: theme.spacing.md,
        },
        uptimeBar: {
            flex: 1,
            height: theme.spacing.xl,
        },
        shareButton: {
            minHeight: 44,
            justifyContent: 'center',
            alignItems: 'center',
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
            marginTop: theme.spacing.xl,
        },
        shareButtonText: {
            ...theme.typography.label,
            color: theme.colors.ink,
        },
    });

export default React.memo(NodeCard);