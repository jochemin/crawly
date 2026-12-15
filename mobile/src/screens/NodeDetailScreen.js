import React, { useEffect, useState, useMemo } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails, fetchNodeV2 } from '../services/api';
import { useTheme } from '../theme';
import { parseSoft, timeAgo } from '../utils/format';
import NodeCard from '../components/NodeCard';

const NodeDetailScreen = ({ route }) => {
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
    const { address } = route.params;
    const [node, setNode] = useState(null);
    const [inboundOnly, setInboundOnly] = useState(null);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        const loadNode = async () => {
            try {
                try {
                    const data = await fetchNodeV2(address);
                    setNode(data);
                } catch (error) {
                    const lastInbound =
                        error && error.status === 404 && error.body && error.body.last_inbound;
                    if (lastInbound) {
                        setInboundOnly(lastInbound);
                        return;
                    }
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

    if (!node && inboundOnly) {
        const software = parseSoft(inboundOnly.soft) || inboundOnly.soft;
        return (
            <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
                <ScrollView style={styles.scrollView} contentContainerStyle={styles.scrollContent}>
                    <Text style={styles.address} selectable>{address}</Text>
                    <Text style={styles.inboundTitle}>Doesn't accept connections</Text>
                    <Text style={styles.inboundText}>
                        Crawly can't connect to this address, but a node on it connected to Crawly{' '}
                        {timeAgo(inboundOnly.last_seen)}.
                    </Text>
                    {software ? <Text style={styles.inboundText}>Software: {software}</Text> : null}
                    {inboundOnly.days > 1 && inboundOnly.first_seen ? (
                        <Text style={styles.inboundText}>
                            Seen on {inboundOnly.days} days since{' '}
                            {new Date(inboundOnly.first_seen).toLocaleDateString()}.
                        </Text>
                    ) : null}
                </ScrollView>
            </SafeAreaView>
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
                {node.last_inbound && node.last_inbound.last_seen ? (
                    <Text style={styles.inboundText}>
                        Last connected to Crawly {timeAgo(node.last_inbound.last_seen)}
                    </Text>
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
        scrollContent: {
            padding: theme.spacing.lg,
        },
        center: {
            flex: 1,
            justifyContent: 'center',
            alignItems: 'center',
            backgroundColor: theme.colors.paper,
        },
        address: {
            ...theme.typography.figure,
            color: theme.colors.ink,
            marginBottom: theme.spacing.md,
        },
        inboundTitle: {
            ...theme.typography.section,
            color: theme.colors.ink,
            marginBottom: theme.spacing.sm,
        },
        inboundText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            marginTop: theme.spacing.sm,
        },
        notFoundText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
        },
    });

export default NodeDetailScreen;