import React, { useEffect, useMemo, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  RefreshControl,
  ActivityIndicator,
  TouchableOpacity,
  Linking,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchBlocks, fetchPropagation } from '../services/api';
import { useTheme } from '../theme';
import { formatNumber, timeAgo } from '../utils/format';

const BLOCKS_LIMIT = 20;

const ERROR_TEXT = 'Could not reach the Crawly server. Pull to refresh.';

const PROP_RANGES = [
  { days: 1, label: '24 h' },
  { days: 7, label: '7 days' },
  { days: 30, label: '30 days' },
];

const NETWORK_LABELS = {
  ipv4: 'IPv4',
  ipv6: 'IPv6',
  onionv3: 'Tor',
  i2p: 'I2P',
};

const VANTAGE_LABELS = {
  main: 'Toronto (with Tor)',
  crawlyback: 'Second server',
};

const toSeconds = (ms) => (ms / 1000).toFixed(1);

const normalizeRows = (rows, labelOf) =>
  Array.isArray(rows)
    ? rows
        .filter((row) => row && Number.isFinite(row.p90_ms))
        .map((row) => ({
          label: labelOf(row),
          p50: Number.isFinite(row.p50_ms) ? row.p50_ms : 0,
          p90: row.p90_ms,
        }))
    : [];

const propagationLine = (propagation) => {
  if (
    !propagation ||
    !Number.isFinite(propagation.p50_ms) ||
    !Number.isFinite(propagation.p90_ms)
  ) {
    return null;
  }
  const p50Seconds = (propagation.p50_ms / 1000).toFixed(1);
  const p90Seconds = (propagation.p90_ms / 1000).toFixed(1);
  return `Half of nodes in ${p50Seconds} s · 90 % in ${p90Seconds} s`;
};

const BlocksScreen = () => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [blocks, setBlocks] = useState(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(null);
  const [propDays, setPropDays] = useState(7);
  const [propData, setPropData] = useState(null);
  const [propLoading, setPropLoading] = useState(true);
  const [propError, setPropError] = useState(null);

  const loadBlocks = async () => {
    try {
      const data = await fetchBlocks(BLOCKS_LIMIT);
      setBlocks(Array.isArray(data) ? data : []);
      setError(null);
    } catch (err) {
      console.error('Error loading blocks:', err);
      setError(err);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  };

  useEffect(() => {
    loadBlocks();
  }, []);

  const onRefresh = () => {
    setRefreshing(true);
    loadBlocks();
  };

  if (loading) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.center}>
          <ActivityIndicator size="large" color={theme.colors.signal} />
        </View>
      </SafeAreaView>
    );
  }

  const list = !error && Array.isArray(blocks) ? blocks : [];

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={onRefresh}
            tintColor={theme.colors.signal}
          />
        }
        contentContainerStyle={styles.scrollContent}
      >
        {error ? (
          <View style={styles.errorContainer}>
            <Text style={styles.errorText}>{ERROR_TEXT}</Text>
          </View>
        ) : list.length === 0 ? (
          <View style={styles.emptyWrap}>
            <Text style={styles.emptyText}>No blocks yet.</Text>
          </View>
        ) : (
          <>
            <Text style={styles.sectionTitle}>Latest blocks</Text>
            <View style={styles.group}>
              {list.map((block, index) => {
                const propagation = propagationLine(block.propagation);
                return (
                  <React.Fragment key={block.hash || String(block.height)}>
                    {index > 0 && <View style={styles.separator} />}
                    <TouchableOpacity
                      style={styles.row}
                      onPress={() =>
                        Linking.openURL(`https://mempool.space/block/${block.hash}`)
                      }
                      accessibilityRole="link"
                      accessibilityLabel={`Block ${formatNumber(
                        block.height
                      )}, open in mempool.space`}
                    >
                      <View style={styles.rowContent}>
                        <Text style={styles.rowTitle}>
                          {`${formatNumber(block.height)} · ${timeAgo(block.time)}`}
                        </Text>
                        <Text style={styles.rowDetail}>
                          {`${block.miner || 'Unknown miner'} · ${formatNumber(
                            block.tx_count
                          )} tx · ${formatNumber(
                            block.feerate ? block.feerate.p50 : null
                          )} sat/vB`}
                        </Text>
                        {propagation && (
                          <Text style={styles.rowPropagation}>{propagation}</Text>
                        )}
                      </View>
                    </TouchableOpacity>
                  </React.Fragment>
                );
              })}
            </View>
          </>
        )}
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
    center: {
      flex: 1,
      justifyContent: 'center',
      alignItems: 'center',
      backgroundColor: theme.colors.paper,
    },
    scrollContent: {
      paddingHorizontal: theme.spacing.lg,
      paddingTop: theme.spacing.md,
      paddingBottom: theme.spacing.xl,
    },
    sectionTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    group: {
      backgroundColor: theme.colors.surface,
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.list,
      overflow: 'hidden',
    },
    row: {
      paddingHorizontal: theme.spacing.md,
      paddingVertical: theme.spacing.md,
      minHeight: 56,
      justifyContent: 'center',
    },
    rowContent: {
      flex: 1,
    },
    rowTitle: {
      ...theme.typography.body,
      color: theme.colors.ink,
    },
    rowDetail: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
      marginTop: theme.spacing.xs,
    },
    rowPropagation: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
      marginTop: theme.spacing.xs,
    },
    separator: {
      height: 1,
      backgroundColor: theme.colors.line,
    },
    emptyWrap: {
      paddingVertical: theme.spacing.lg,
      paddingHorizontal: theme.spacing.md,
      alignItems: 'center',
    },
    emptyText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
    errorContainer: {
      paddingVertical: theme.spacing.xl,
      paddingHorizontal: theme.spacing.lg,
      alignItems: 'center',
    },
    errorText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
  });

export default BlocksScreen;