import React from 'react';
import { View, Text, StyleSheet, Share, TouchableOpacity } from 'react-native';
import { Ionicons } from '@expo/vector-icons';
import { colors, spacing, radius, typography, card } from '../theme';
import { formatPct } from '../utils/format';
import { useFavorites } from '../services/FavoritesContext';

const NETWORK_META = {
    ipv4: { label: 'IPv4', color: colors.ipv4 },
    ipv6: { label: 'IPv6', color: colors.ipv6 },
    onionv3: { label: 'Tor', color: colors.tor },
    i2p: { label: 'I2P', color: colors.i2p },
    cjdns: { label: 'CJDNS', color: colors.cjdns },
};

const SOFTWARE_NAMES = {
    satoshi: 'Bitcoin Core',
    knots: 'Bitcoin Knots',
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

// "/Satoshi:30.0.0/" -> "Bitcoin Core 30.0.0", "/Knots:0.21.1/" -> "Bitcoin Knots 0.21.1"
const parseSoft = (soft) => {
    if (typeof soft !== 'string' || soft.length === 0) return null;
    const match = soft.match(/^\/?([A-Za-z][A-Za-z0-9_-]*)(?::([^/]*))?\/?$/);
    if (!match) return null;
    const name = SOFTWARE_NAMES[match[1].toLowerCase()] || match[1];
    const version = (match[2] || '').trim();
    return version ? `${name} ${version}` : name;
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

// Green when all checks ok, amber when mixed, red when only failures, grey with no data
const uptimeBarColor = (day) => {
    const ok = typeof day.ok === 'number' ? day.ok : 0;
    const fail = typeof day.fail === 'number' ? day.fail : 0;
    if (ok > 0 && fail > 0) return colors.warning;
    if (ok > 0) return colors.success;
    if (fail > 0) return colors.danger;
    return colors.border;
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

    const meta = NETWORK_META[node.network] || { label: node.network || 'Unknown', color: colors.textSecondary };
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
                        color={isFav ? colors.accent : colors.textSecondary}
                    />
                </TouchableOpacity>
                <Text style={styles.address} selectable>{node.address}</Text>
                <View style={styles.badges}>
                    <View style={[styles.badge, { backgroundColor: `${meta.color}26`, borderColor: meta.color }]}>
                        <Text style={[styles.badgeText, { color: meta.color }]}>{meta.label}</Text>
                    </View>
                    <View
                        style={[
                            styles.badge,
                            node.incoming
                                ? { backgroundColor: `${colors.success}26`, borderColor: colors.success }
                                : { backgroundColor: colors.surfaceAlt, borderColor: colors.border },
                        ]}
                    >
                        <Text
                            style={[
                                styles.badgeText,
                                node.incoming ? { color: colors.success } : { color: colors.textSecondary },
                            ]}
                        >
                            {node.incoming ? 'Reachable' : 'Not reachable'}
                        </Text>
                    </View>
                    {node.hosting && (
                        <View style={[styles.badge, { backgroundColor: `${colors.info}26`, borderColor: colors.info }]}>
                            <Text style={[styles.badgeText, { color: colors.info }]}>Cloud hosted</Text>
                        </View>
                    )}
                    {node.cluster && (
                        <View style={[styles.badge, { backgroundColor: `${colors.accent}26`, borderColor: colors.accent }]}>
                            <Text style={[styles.badgeText, { color: colors.accent }]}>
                                {`Part of a cluster of ${Number(node.cluster.nodes || 0).toLocaleString()} nodes (${node.cluster.prefix || 'unknown'})`}
                            </Text>
                        </View>
                    )}
                </View>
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
                <>
                    <Text style={styles.infoText}>
                        {flag ? `${flag}  ` : ''}
                        {locationText || 'Unknown location'}
                    </Text>
                    {(node.isp || node.asn) && (
                        <Text style={styles.infoText}>
                            {[node.asn ? `AS${node.asn}` : null, node.isp].filter(Boolean).join(' · ')}
                        </Text>
                    )}
                </>
            ) : (
                <Text style={styles.infoText}>Hidden service – location not available</Text>
            )}

            <Text style={styles.sectionTitle}>Activity</Text>
            {clientLine && (
                <View style={styles.row}>
                    <Text style={styles.rowLabel}>Client</Text>
                    <Text style={styles.rowValueText}>{clientLine}</Text>
                </View>
            )}
            <View style={styles.row}>
                <Text style={styles.rowLabel}>First seen</Text>
                <View style={styles.rowValue}>
                    <Text style={styles.rowValueText}>{relativeTime(firstSeen) || 'Unknown'}</Text>
                    {absoluteDate(firstSeen) && <Text style={styles.mutedText}>{absoluteDate(firstSeen)}</Text>}
                </View>
            </View>
            <View style={styles.row}>
                <Text style={styles.rowLabel}>Last seen</Text>
                <View style={styles.rowValue}>
                    <Text style={styles.rowValueText}>{relativeTime(lastSeen) || 'Unknown'}</Text>
                    {absoluteDate(lastSeen) && <Text style={styles.mutedText}>{absoluteDate(lastSeen)}</Text>}
                </View>
            </View>
            <View style={styles.row}>
                <Text style={styles.rowLabel}>Reported height</Text>
                <Text style={styles.rowValueText}>
                    {typeof node.start_height === 'number' ? node.start_height.toLocaleString() : 'Unknown'}
                </Text>
            </View>
            <View style={styles.row}>
                <Text style={styles.rowLabel}>Protocol version</Text>
                <Text style={styles.rowValueText}>
                    {typeof node.protocol_version === 'number' ? `v${node.protocol_version}` : 'Unknown'}
                </Text>
            </View>
            <View style={styles.row}>
                <Text style={styles.rowLabel}>Reliability score</Text>
                <Text style={styles.rowValueText}>
                    {typeof node.reliability_score === 'number' ? node.reliability_score : 'Unknown'}
                </Text>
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
                                    style={[styles.uptimeBar, { backgroundColor: uptimeBarColor(day) }]}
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

const styles = StyleSheet.create({
    card: {
        ...card,
        padding: spacing.xl,
        elevation: 4,
    },
    headerRow: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'center',
        marginBottom: spacing.lg,
    },
    favoriteButton: {
        width: 44,
        height: 44,
        alignItems: 'center',
        justifyContent: 'center',
        marginRight: spacing.sm,
    },
    address: {
        ...typography.h3,
        color: colors.text,
        flex: 1,
        marginRight: spacing.md,
    },
    badges: {
        flexDirection: 'row',
        flexWrap: 'wrap',
        justifyContent: 'flex-end',
        gap: spacing.xs,
    },
    badge: {
        borderWidth: 1,
        borderRadius: radius.pill,
        paddingHorizontal: spacing.md,
        paddingVertical: spacing.xs,
    },
    badgeText: {
        ...typography.caption,
        fontWeight: '700',
    },
    sectionTitle: {
        ...typography.caption,
        color: colors.textMuted,
        fontWeight: '700',
        textTransform: 'uppercase',
        letterSpacing: 0.5,
        marginTop: spacing.lg,
        marginBottom: spacing.sm,
    },
    softwareName: {
        ...typography.body,
        color: colors.text,
        fontWeight: '600',
    },
    rawText: {
        ...typography.caption,
        color: colors.textMuted,
        marginTop: spacing.xs,
    },
    chipRow: {
        flexDirection: 'row',
        flexWrap: 'wrap',
        gap: spacing.sm,
    },
    chip: {
        backgroundColor: colors.surfaceAlt,
        borderWidth: 1,
        borderColor: colors.border,
        borderRadius: radius.pill,
        paddingHorizontal: spacing.md,
        paddingVertical: spacing.xs,
    },
    chipText: {
        ...typography.caption,
        color: colors.textSecondary,
    },
    infoText: {
        ...typography.body,
        color: colors.text,
        marginBottom: spacing.xs,
    },
    row: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'flex-start',
        paddingVertical: spacing.sm,
    },
    rowLabel: {
        ...typography.body,
        color: colors.textSecondary,
        flex: 1,
        marginRight: spacing.md,
    },
    rowValue: {
        alignItems: 'flex-end',
        flex: 1.5,
    },
    rowValueText: {
        ...typography.body,
        color: colors.text,
        textAlign: 'right',
    },
    mutedText: {
        ...typography.caption,
        color: colors.textMuted,
        marginTop: spacing.xs,
        textAlign: 'right',
    },
    uptimeTiles: {
        flexDirection: 'row',
        gap: spacing.sm,
    },
    uptimeTile: {
        flex: 1,
        backgroundColor: colors.surfaceAlt,
        borderWidth: 1,
        borderColor: colors.border,
        borderRadius: radius.md,
        paddingVertical: spacing.md,
        alignItems: 'center',
    },
    uptimeTileLabel: {
        ...typography.caption,
        color: colors.textSecondary,
        marginBottom: spacing.xs,
    },
    uptimeTileValue: {
        ...typography.h3,
        ...typography.number,
        color: colors.text,
    },
    uptimeStrip: {
        flexDirection: 'row',
        gap: spacing.xs,
        marginTop: spacing.md,
    },
    uptimeBar: {
        flex: 1,
        height: spacing.xl,
    },
    shareButton: {
        minHeight: 44,
        justifyContent: 'center',
        alignItems: 'center',
        backgroundColor: colors.accent,
        borderRadius: radius.md,
        marginTop: spacing.xl,
    },
    shareButtonText: {
        ...typography.h3,
        color: colors.accentText,
    },
});

export default React.memo(NodeCard);