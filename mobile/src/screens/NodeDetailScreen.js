import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails } from '../services/api';
import { colors, spacing, radius, typography, card } from '../theme';

const NodeDetailScreen = ({ route }) => {
    const { address } = route.params;
    const [node, setNode] = useState(null);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        const loadNode = async () => {
            try {
                const data = await fetchNodeDetails(address);
                setNode(data);
            } catch (error) {
                console.error(error);
            } finally {
                setLoading(false);
            }
        };
        loadNode();
    }, [address]);

    if (loading) {
        return (
            <View style={styles.center}>
                <ActivityIndicator size="large" color={colors.accent} />
            </View>
        );
    }

    if (!node) {
        return (
            <View style={styles.center}>
                <Text style={styles.notFoundText}>Node not found</Text>
            </View>
        );
    }

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <ScrollView style={styles.scrollView}>
                <View style={styles.card}>
                    <Text style={styles.label}>Address</Text>
                    <Text style={styles.value}>{node.address}</Text>

                    <Text style={styles.label}>User Agent</Text>
                    <Text style={styles.value}>{node.soft || 'N/A'}</Text>

                    <Text style={styles.label}>Country</Text>
                    <Text style={styles.value}>{node.country || 'N/A'}</Text>

                    <Text style={styles.label}>Last Detected</Text>
                    <Text style={styles.value}>
                        {node.detected ? new Date(node.detected).toLocaleString() : 'N/A'}
                    </Text>

                    <Text style={styles.label}>BIP110 Signal</Text>
                    <Text style={[styles.value, { color: node.bip110_signal ? colors.success : colors.danger }]}>
                        {node.bip110_signal ? '✓ Signaling' : '✗ Not signaling'}
                    </Text>
                </View>
            </ScrollView>
        </SafeAreaView>
    );
};

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: colors.bg,
    },
    scrollView: {
        padding: spacing.lg,
    },
    center: {
        flex: 1,
        justifyContent: 'center',
        alignItems: 'center',
        backgroundColor: colors.bg,
    },
    notFoundText: {
        ...typography.body,
        color: colors.text,
    },
    card: {
        ...card,
        padding: spacing.xl,
        elevation: 2,
    },
    label: {
        fontSize: 14,
        color: colors.textSecondary,
        marginTop: spacing.md,
    },
    value: {
        ...typography.h3,
        color: colors.text,
        marginTop: spacing.xs,
    },
});

export default NodeDetailScreen;