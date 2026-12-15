import React, { useEffect, useState, useMemo } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails, fetchNodeV2 } from '../services/api';
import { useTheme } from '../theme';
import NodeCard from '../components/NodeCard';

const NodeDetailScreen = ({ route }) => {
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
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
                <ActivityIndicator size="large" color={theme.colors.signal} />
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
            <ScrollView style={styles.scrollView} contentContainerStyle={styles.scrollContent}>
                <NodeCard node={node} />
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
        scrollContent: {
            padding: theme.spacing.lg,
        },
        center: {
            flex: 1,
            justifyContent: 'center',
            alignItems: 'center',
            backgroundColor: theme.colors.paper,
        },
        notFoundText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
        },
    });

export default NodeDetailScreen;