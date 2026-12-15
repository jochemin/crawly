import React, { useEffect, useState, useMemo } from 'react';
import { View, Text, StyleSheet, FlatList, ActivityIndicator, TouchableOpacity, TextInput } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MaterialCommunityIcons } from '@expo/vector-icons';
import { fetchRecentNodes, searchNodes } from '../services/api';
import { useNavigation } from '@react-navigation/native';
import { useTheme } from '../theme';
import { parseSoft } from '../utils/format';

const NETWORK_TILES = {
    ipv4: 'ip-network',
    ipv6: 'ip-network-outline',
    onion: 'incognito',
    i2p: 'vector-polyline',
    cjdns: 'hexagon-multiple-outline',
};

// The list endpoint does not return the network type, so derive it from the
// address format.
const networkFromAddress = (address) => {
    const value = (address || '').toLowerCase();
    if (value.endsWith('.onion')) return 'onion';
    if (value.endsWith('.i2p')) return 'i2p';
    if (value.includes(':')) return 'ipv6';
    return 'ipv4';
};

const NodeListScreen = () => {
    const navigation = useNavigation();
    const theme = useTheme();
    const styles = useMemo(() => makeStyles(theme), [theme]);
    const [nodes, setNodes] = useState([]);
    const [loading, setLoading] = useState(false);
    const [page, setPage] = useState(1);
    const [hasMore, setHasMore] = useState(true);
    const [searchQuery, setSearchQuery] = useState('');
    const [isSearching, setIsSearching] = useState(false);

    const loadNodes = async (pageNum = 1, shouldRefresh = false) => {
        if (loading) return;
        setLoading(true);
        try {
            const newNodes = await fetchRecentNodes(20, pageNum);
            if (shouldRefresh) {
                setNodes(newNodes);
            } else {
                setNodes(prev => [...prev, ...newNodes]);
            }
            setHasMore(newNodes.length === 20);
            setPage(pageNum);
        } catch (error) {
            console.error(error);
        } finally {
            setLoading(false);
        }
    };

    const handleSearch = async () => {
        if (!searchQuery.trim()) {
            setIsSearching(false);
            loadNodes(1, true);
            return;
        }
        setLoading(true);
        setIsSearching(true);
        try {
            const results = await searchNodes(searchQuery);
            setNodes(results);
            setHasMore(false);
        } catch (error) {
            console.error(error);
        } finally {
            setLoading(false);
        }
    };

    useEffect(() => {
        loadNodes();
    }, []);

    const renderItem = ({ item }) => {
        const network = networkFromAddress(item.address);
        const color = theme.colors.net[network] || theme.colors.ink2;
        const subtitle = parseSoft(item.soft) || 'Unknown software';
        return (
            <TouchableOpacity
                style={styles.row}
                onPress={() => navigation.navigate('NodeDetail', { address: item.address })}
                accessibilityRole="button"
                accessibilityLabel={`Node ${item.address}`}
            >
                <View style={[styles.tile, { backgroundColor: `${color}1F` }]}>
                    <MaterialCommunityIcons name={NETWORK_TILES[network]} size={20} color={color} />
                </View>
                <View style={styles.rowText}>
                    <Text style={styles.address} numberOfLines={1}>{item.address}</Text>
                    <Text style={styles.subtitle} numberOfLines={1}>{subtitle}</Text>
                </View>
                <Text style={styles.trailing}>{item.country || '—'}</Text>
            </TouchableOpacity>
        );
    };

    const renderFooter = () => {
        if (!loading) return null;
        return <ActivityIndicator style={{ margin: theme.spacing.xl }} size="small" color={theme.colors.signal} />;
    };

    const renderSeparator = () => <View style={styles.separator} />;

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <View style={styles.searchContainer}>
                <TextInput
                    style={styles.searchInput}
                    placeholder="Search IP or software"
                    placeholderTextColor={theme.colors.ink2}
                    value={searchQuery}
                    onChangeText={setSearchQuery}
                    onSubmitEditing={handleSearch}
                    returnKeyType="search"
                />
            </View>
            <FlatList
                style={styles.group}
                data={nodes}
                renderItem={renderItem}
                keyExtractor={(item) => item.address}
                ItemSeparatorComponent={renderSeparator}
                onEndReached={() => {
                    if (hasMore && !loading && !isSearching) {
                        loadNodes(page + 1);
                    }
                }}
                onEndReachedThreshold={0.5}
                ListFooterComponent={renderFooter}
                ListEmptyComponent={
                    !loading && nodes.length === 0 ? (
                        <View style={styles.empty}>
                            <Text style={styles.emptyText}>No nodes found.</Text>
                        </View>
                    ) : null
                }
                refreshing={loading && page === 1}
                onRefresh={() => {
                    if (isSearching) {
                        handleSearch();
                    } else {
                        loadNodes(1, true);
                    }
                }}
            />
        </SafeAreaView>
    );
};

const makeStyles = (theme) =>
    StyleSheet.create({
        container: {
            flex: 1,
            backgroundColor: theme.colors.paper,
        },
        searchContainer: {
            paddingHorizontal: theme.spacing.lg,
            paddingTop: theme.spacing.lg,
            paddingBottom: theme.spacing.md,
        },
        searchInput: {
            backgroundColor: theme.colors.surface,
            borderWidth: 1,
            borderColor: theme.colors.line,
            borderRadius: theme.radius.pill,
            paddingHorizontal: theme.spacing.lg,
            paddingVertical: theme.spacing.md,
            minHeight: 44,
            ...theme.typography.body,
            color: theme.colors.ink,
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
        row: {
            minHeight: 56,
            flexDirection: 'row',
            alignItems: 'center',
            paddingHorizontal: theme.spacing.md,
            paddingVertical: theme.spacing.md,
            gap: theme.spacing.md,
        },
        tile: {
            width: 36,
            height: 36,
            borderRadius: theme.radius.tile,
            alignItems: 'center',
            justifyContent: 'center',
        },
        rowText: {
            flex: 1,
        },
        address: {
            ...theme.typography.body,
            color: theme.colors.ink,
        },
        subtitle: {
            ...theme.typography.label,
            color: theme.colors.ink2,
            marginTop: 2,
        },
        trailing: {
            ...theme.typography.figure,
            color: theme.colors.ink,
        },
        separator: {
            height: 1,
            backgroundColor: theme.colors.line,
        },
        empty: {
            flex: 1,
            alignItems: 'center',
            justifyContent: 'center',
            padding: theme.spacing.xl,
        },
        emptyText: {
            ...theme.typography.body,
            color: theme.colors.ink2,
            textAlign: 'center',
        },
    });

export default NodeListScreen;