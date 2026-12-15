import React, { useState, useMemo } from 'react';
import { View, Text, TextInput, TouchableOpacity, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Ionicons } from '@expo/vector-icons';
import { checkNode } from '../services/api';
import { useFavorites } from '../services/FavoritesContext';
import { useTheme } from '../theme';
import { formatNumber } from '../utils/format';

// Splits user input into a clean address and an optional embedded port:
// "ipv4:port", "[ipv6]:port", ".onion:port" or ".b32.i2p:port"
const normalizeAddress = (input) => {
    const trimmed = input.trim();
    let port = null;

    // Bracketed IPv6: "[ipv6]" or "[ipv6]:port"
    if (trimmed.startsWith('[')) {
        const closing = trimmed.indexOf(']');
        if (closing !== -1) {
            const rest = trimmed.slice(closing + 1);
            if (rest.startsWith(':')) {
                const parsed = Number.parseInt(rest.slice(1), 10);
                if (Number.isInteger(parsed)) port = parsed;
            }
            return { address: trimmed.slice(1, closing), port };
        }
    }

    // Exactly one colon: IPv4, .onion, .i2p or hostname with port -> split off ":port"
    let address = trimmed;
    if ((address.match(/:/g) || []).length === 1) {
        const colonAt = address.indexOf(':');
        const parsed = Number.parseInt(address.slice(colonAt + 1), 10);
        if (Number.isInteger(parsed)) port = parsed;
        address = address.slice(0, colonAt);
    }

    // Lowercase .onion/.i2p addresses
    const lowerCased = address.toLowerCase();
    if (lowerCased.endsWith('.onion') || lowerCased.endsWith('.i2p')) {
        return { address: lowerCased, port };
    }

    return { address, port };
};

const validPort = (value) => Number.isInteger(value) && value >= 1 && value <= 65535;

const TROUBLESHOOTING_TIPS = [
    'Open/forward TCP port 8333 on your router',
    'Check listen=1 in bitcoin.conf',
    'For Tor, check your onion service',
];

const ReachableResult = ({ result, theme, styles }) => (
    <View style={styles.card}>
        <View style={styles.verdictRow}>
            <Ionicons name="checkmark-circle" size={32} color={theme.colors.up} accessibilityLabel="Success" />
            <Text style={[styles.verdictText, { color: theme.colors.up }]}>Reachable</Text>
        </View>
        <View style={styles.group}>
            <View style={styles.factRow}>
                <Text style={styles.rowLabel}>Latency</Text>
                <Text style={styles.rowValue}>
                    {typeof result.latency_ms === 'number' ? `${formatNumber(result.latency_ms)} ms` : 'Unknown'}
                </Text>
            </View>
            {result.user_agent ? (
                <>
                    <View style={styles.separator} />
                    <View style={styles.factRow}>
                        <Text style={styles.rowLabel}>User agent</Text>
                        <Text style={styles.rowValue}>{result.user_agent}</Text>
                    </View>
                </>
            ) : null}
            {typeof result.protocol_version === 'number' ? (
                <>
                    <View style={styles.separator} />
                    <View style={styles.factRow}>
                        <Text style={styles.rowLabel}>Protocol version</Text>
                        <Text style={styles.rowValue}>v{result.protocol_version}</Text>
                    </View>
                </>
            ) : null}
            {typeof result.start_height === 'number' ? (
                <>
                    <View style={styles.separator} />
                    <View style={styles.factRow}>
                        <Text style={styles.rowLabel}>Height</Text>
                        <Text style={styles.rowValue}>{formatNumber(result.start_height)}</Text>
                    </View>
                </>
            ) : null}
        </View>
        {Array.isArray(result.services) && result.services.length > 0 ? (
            <>
                <Text style={styles.sectionTitle}>Services</Text>
                <View style={styles.chipRow}>
                    {result.services.map((service) => (
                        <View key={service} style={styles.chip}>
                            <Text style={styles.chipText}>{service}</Text>
                        </View>
                    ))}
                </View>
            </>
        ) : null}
    </View>
);

const UnreachableResult = ({ result, theme, styles }) => (
    <View style={styles.card}>
        <View style={styles.verdictRow}>
            <Ionicons name="close-circle" size={32} color={theme.colors.down} accessibilityLabel="Error" />
            <Text style={[styles.verdictText, { color: theme.colors.down }]}>Not reachable</Text>
        </View>
        {result.error ? (
            <Text style={styles.reasonText}>Reason: {result.error}</Text>
        ) : null}
        <Text style={styles.sectionTitle}>Troubleshooting tips</Text>
        {TROUBLESHOOTING_TIPS.map((tip) => (
            <View key={tip} style={styles.tipRow}>
                <Text style={styles.tipBullet}>•</Text>
                <Text style={styles.tipText}>{tip}</Text>
            </View>
        ))}
    </View>
);

const CheckNodeScreen = ({ navigation, route }) => {
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
    const [address, setAddress] = useState(route?.params?.address || '');
    const [port, setPort] = useState(
        route?.params?.port != null ? String(route.params.port) : '8333'
    );
    const [loading, setLoading] = useState(false);
    const [result, setResult] = useState(null);
    const [error, setError] = useState('');
    const { isFavorite, addFavorite } = useFavorites();

    const handleCheck = async () => {
        if (!address.trim()) {
            setError('Enter an address to check.');
            return;
        }

        const { address: normalized, port: embeddedPort } = normalizeAddress(address);
        let targetPort = embeddedPort;
        if (!validPort(targetPort)) {
            const rawPort = port.trim();
            targetPort = rawPort === '' ? 8333 : Number.parseInt(rawPort, 10);
            if (!validPort(targetPort)) {
                setError('Enter a valid port (1-65535).');
                return;
            }
        }

        setLoading(true);
        setError('');
        setResult(null);
        try {
            const data = await checkNode(normalized, targetPort);
            setResult(data);
        } catch (err) {
            if (err.status === 429) {
                setError('Too many checks, try again later.');
            } else if (err.timeout) {
                setError('The server did not respond. Please try again.');
            } else if (err.status === 400) {
                setError('Invalid address or port.');
            } else {
                setError('Could not check the node. Check your connection and try again.');
            }
            console.error(err);
        } finally {
            setLoading(false);
        }
    };

    const handleAddFavorite = async () => {
        if (!result) return;
        try {
            await addFavorite(result.address);
        } catch (err) {
            console.warn('Could not add favorite:', err);
        }
    };

    const isFav = result ? isFavorite(result.address) : false;

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <ScrollView
                style={styles.scrollView}
                contentContainerStyle={styles.content}
                keyboardShouldPersistTaps="handled"
            >
                <Text style={styles.label}>Address</Text>
                <TextInput
                    style={styles.input}
                    placeholder="IPv4, IPv6, .onion or .b32.i2p (port optional)"
                    placeholderTextColor={theme.colors.ink2}
                    value={address}
                    onChangeText={setAddress}
                    autoCapitalize="none"
                    autoCorrect={false}
                    accessibilityLabel="Node address"
                />

                <Text style={styles.label}>Port</Text>
                <TextInput
                    style={styles.input}
                    placeholder="8333"
                    placeholderTextColor={theme.colors.ink2}
                    value={port}
                    onChangeText={setPort}
                    keyboardType="number-pad"
                    maxLength={5}
                    accessibilityLabel="Node port"
                />

                <TouchableOpacity
                    style={[styles.primaryButton, loading && styles.primaryButtonDisabled]}
                    onPress={handleCheck}
                    disabled={loading}
                    accessibilityRole="button"
                    accessibilityLabel="Check now"
                >
                    {loading ? (
                        <ActivityIndicator color={theme.colors.onSignal} />
                    ) : (
                        <Text style={styles.primaryButtonText}>Check now</Text>
                    )}
                </TouchableOpacity>

                {loading ? (
                    <View style={styles.loadingBox} accessibilityLiveRegion="polite">
                        <ActivityIndicator size="large" color={theme.colors.signal} />
                        <Text style={styles.loadingText}>
                            Connecting to your node… (Tor/I2P can take up to 30 s)
                        </Text>
                    </View>
                ) : null}

                {error ? (
                    <Text style={styles.errorText} accessibilityLiveRegion="polite">{error}</Text>
                ) : null}

                {result && result.reachable ? (
                    <ReachableResult result={result} theme={theme} styles={styles} />
                ) : null}
                {result && !result.reachable ? (
                    <UnreachableResult result={result} theme={theme} styles={styles} />
                ) : null}

                {result ? (
                    <View style={styles.actions}>
                        <TouchableOpacity
                            style={styles.secondaryButton}
                            onPress={() => navigation.navigate('NodeDetail', { address: result.address })}
                            accessibilityRole="button"
                            accessibilityLabel="View node in Crawly database"
                        >
                            <Ionicons name="database-outline" size={18} color={theme.colors.ink2} />
                            <Text style={styles.secondaryButtonText}>View in Crawly database</Text>
                        </TouchableOpacity>
                        <TouchableOpacity
                            style={[styles.secondaryButton, isFav && styles.secondaryButtonDisabled]}
                            onPress={handleAddFavorite}
                            disabled={isFav}
                            accessibilityRole="button"
                            accessibilityLabel={isFav ? 'Already in My Nodes' : 'Add to My Nodes'}
                        >
                            <Ionicons
                                name={isFav ? 'star' : 'star-outline'}
                                size={18}
                                color={isFav ? theme.colors.signal : theme.colors.ink2}
                            />
                            <Text style={styles.secondaryButtonText}>
                                {isFav ? 'In My Nodes' : 'Add to My Nodes'}
                            </Text>
                        </TouchableOpacity>
                    </View>
                ) : null}
            </ScrollView>
        </SafeAreaView>
    );
};

const makeStyles = (theme) =>
    StyleSheet.create({
        container: {
            flex: 1,
            backgroundColor: theme.colors.paper,
        },
        scrollView: {
            flex: 1,
        },
        content: {
            padding: theme.spacing.lg,
            paddingBottom: theme.spacing.xl,
        },
        label: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginBottom: theme.spacing.xs,
            marginTop: theme.spacing.lg,
        },
        input: {
            backgroundColor: theme.colors.surface,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.lg,
            minHeight: 48,
            borderWidth: 1,
            borderColor: theme.colors.line,
            ...theme.typography.body,
            color: theme.colors.ink,
        },
        primaryButton: {
            minHeight: 48,
            backgroundColor: theme.colors.signal,
            borderRadius: theme.radius.pill,
            justifyContent: 'center',
            alignItems: 'center',
            marginTop: theme.spacing.xl,
        },
        primaryButtonDisabled: {
            opacity: 0.6,
        },
        primaryButtonText: {
            ...theme.typography.section,
            color: theme.colors.onSignal,
        },
        loadingBox: {
            alignItems: 'center',
            gap: theme.spacing.md,
            marginTop: theme.spacing.xl,
        },
        loadingText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            textAlign: 'center',
        },
        errorText: {
            ...theme.typography.body,
            color: theme.colors.down,
            marginTop: theme.spacing.lg,
            textAlign: 'center',
        },
        card: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.panel,
            padding: theme.spacing.lg,
            marginTop: theme.spacing.xl,
        },
        verdictRow: {
            flexDirection: 'row',
            alignItems: 'center',
            gap: theme.spacing.sm,
            marginBottom: theme.spacing.md,
        },
        verdictText: {
            ...theme.typography.title,
        },
        sectionTitle: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginTop: theme.spacing.lg,
            marginBottom: theme.spacing.sm,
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
            ...theme.typography.body,
            color: theme.colors.ink,
            flex: 1.5,
            textAlign: 'right',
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
        reasonText: {
            ...theme.typography.body,
            color: theme.colors.ink,
        },
        tipRow: {
            flexDirection: 'row',
            alignItems: 'flex-start',
            marginBottom: theme.spacing.sm,
        },
        tipBullet: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            marginRight: theme.spacing.sm,
        },
        tipText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            flex: 1,
        },
        actions: {
            gap: theme.spacing.md,
            marginTop: theme.spacing.xl,
        },
        secondaryButton: {
            minHeight: 44,
            flexDirection: 'row',
            alignItems: 'center',
            justifyContent: 'center',
            gap: theme.spacing.sm,
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
        },
        secondaryButtonDisabled: {
            opacity: 0.7,
        },
        secondaryButtonText: {
            ...theme.typography.label,
            color: theme.colors.ink,
        },
    });

export default CheckNodeScreen;