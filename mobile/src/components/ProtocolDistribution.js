import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, spacing, radius, typography, card } from '../theme';

const ProtocolBar = ({ label, value, total, color }) => {
  const percentage = total > 0 ? (value / total) * 100 : 0;
  
  return (
    <View style={styles.container}>
      <View style={styles.header}>
        <Text style={styles.label} numberOfLines={1} adjustsFontSizeToFit={true}>{label}</Text>
        <Text style={styles.value} numberOfLines={1} adjustsFontSizeToFit={true}>{value.toLocaleString()}</Text>
      </View>
      <View style={styles.barBackground}>
        <View 
          style={[
            styles.barFill, 
            { width: `${percentage}%`, backgroundColor: color }
          ]} 
        />
      </View>
    </View>
  );
};

const ProtocolDistribution = ({ data }) => {
  const total = data.ipv4 + data.ipv6 + data.tor + data.i2p;
  
  return (
    <View style={styles.card}>
      <Text style={styles.title}>Protocol Distribution</Text>
      <ProtocolBar label="IPv4" value={data.ipv4} total={total} color={colors.ipv4} />
      <ProtocolBar label="IPv6" value={data.ipv6} total={total} color={colors.ipv6} />
      <ProtocolBar label="Tor" value={data.tor} total={total} color={colors.tor} />
      <ProtocolBar label="I2P" value={data.i2p} total={total} color={colors.i2p} />
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    ...card,
    padding: spacing.xl,
    margin: spacing.lg,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
  },
  title: {
    ...typography.h2,
    color: colors.text,
    marginBottom: spacing.lg,
  },
  container: {
    marginBottom: spacing.lg,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginBottom: spacing.sm,
  },
  label: {
    color: colors.textSecondary,
    fontSize: 14,
    fontWeight: '600',
  },
  value: {
    color: colors.text,
    fontSize: 14,
    fontWeight: 'bold',
  },
  barBackground: {
    height: 8,
    backgroundColor: colors.border,
    borderRadius: 4,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    borderRadius: 4,
  },
});

export default ProtocolDistribution;
