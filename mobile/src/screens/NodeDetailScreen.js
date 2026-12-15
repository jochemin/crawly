import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails, fetchNodeV2 } from '../services/api';
import { colors, spacing, typography } from '../theme';
import NodeCard from '../components/NodeCard';

const NodeDetailScreen = ({ route }) => {
    const { address } = route.params;
    const [node, setNode] = useState(null);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        const loadNode = async () => {
            try {
                try {
                    const data = await fetchNodeV2(address);
                    setNode(data);
                } catch (error) {
                    console.warn('Node v2 fetch failed, falling back to v1:', error);
                    const data = await fetchNodeDetails(address);
                    setNode(data);
                }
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
                <NodeCard node={node} />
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
});

export default NodeDetailScreen;