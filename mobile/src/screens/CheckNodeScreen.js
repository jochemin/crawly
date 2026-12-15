import React, { useState } from 'react';
import { View, Text, TextInput, TouchableOpacity, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails } from '../services/api';
import { colors, spacing, radius, typography } from '../theme';
import NodeCard from '../components/NodeCard';

const normalizeAddress = (input) => {
    const trimmed = input.trim();

    // Bracketed IPv6: "[ipv6]" or "[ipv6]:port"
    if (trimmed.startsWith('[')) {
        const closing = trimmed.indexOf(']');
        if (closing !== -1) {
            return trimmed.slice(1, closing);
        }
    }

    // Exactly one colon: IPv4, .onion, .i2p or hostname with port -> drop ":port"
    let address = trimmed;
    if ((address.match(/:/g) || []).length === 1) {
        address = address.slice(0, address.indexOf(':'));
    }

    // Lowercase .onion/.i2p addresses
    const lowerCased = address.toLowerCase();
    if (lowerCased.endsWith('.onion') || lowerCased.endsWith('.i2p')) {
        return lowerCased;
    }

    return address;
};

const CheckNodeScreen = () => {
    const [address, setAddress] = useState('');
    const [node, setNode] = useState(null);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState('');

    const handleCheck = async () => {
        if (!address.trim()) return;
        setLoading(true);
        setError('');
        setNode(null);
        try {
            const data = await fetchNodeDetails(normalizeAddress(address));
            if (data) {
                setNode(data);
            } else {
                setError('Node not found');
            }
        } catch (err) {
            if (err.status === 404) {
                setError('Node not found. It may not have been discovered yet, or it has been offline for more than 2 days.');
            } else if (err.timeout) {
                setError('The server did not respond. Please try again.');
            } else {
                setError('Could not check the node. Check your connection and try again.');
            }
            console.error(err);
        } finally {
            setLoading(false);
        }
    };

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <View style={styles.inputContainer}>
                <TextInput
                    style={styles.input}
                    placeholder="IP, [IPv6], .onion or .i2p (port optional)"
                    placeholderTextColor={colors.textMuted}
                    value={address}
                    onChangeText={setAddress}
                    autoCapitalize="none"
                    autoCorrect={false}
                />
                <TouchableOpacity
                    style={styles.button}
                    onPress={handleCheck}
                    disabled={loading}
                    accessibilityRole="button"
                    accessibilityLabel="Check node"
                >
                    {loading ? (
                        <ActivityIndicator color={colors.accentText} size="small" />
                    ) : (
                        <Text style={styles.buttonText}>Check</Text>
                    )}
                </TouchableOpacity>
            </View>

            <ScrollView style={styles.resultContainer}>
                {error ? <Text style={styles.errorText}>{error}</Text> : null}

                {node && <NodeCard node={node} />}
            </ScrollView>
        </SafeAreaView>
    );
};

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: colors.bg,
        padding: spacing.lg,
    },
    inputContainer: {
        flexDirection: 'row',
        marginBottom: spacing.xl,
    },
    input: {
        flex: 1,
        backgroundColor: colors.surfaceAlt,
        borderRadius: radius.md,
        padding: spacing.lg,
        marginRight: spacing.md,
        borderWidth: 1,
        borderColor: colors.border,
        ...typography.body,
        color: colors.text,
    },
    button: {
        backgroundColor: colors.accent,
        paddingHorizontal: spacing.xl,
        justifyContent: 'center',
        borderRadius: radius.md,
    },
    buttonText: {
        ...typography.h3,
        color: colors.accentText,
    },
    resultContainer: {
        flex: 1,
    },
    errorText: {
        ...typography.body,
        color: colors.danger,
        marginBottom: spacing.lg,
        textAlign: 'center',
    },
});

export default CheckNodeScreen;
