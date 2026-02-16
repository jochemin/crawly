import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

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
      <ProtocolBar label="IPv4" value={data.ipv4} total={total} color="#4A90D9" />
      <ProtocolBar label="IPv6" value={data.ipv6} total={total} color="#7B68EE" />
      <ProtocolBar label="Tor" value={data.tor} total={total} color="#9B59B6" />
      <ProtocolBar label="I2P" value={data.i2p} total={total} color="#E74C3C" />
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    backgroundColor: '#1F4068',
    borderRadius: 16,
    padding: 20,
    margin: 16,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
  },
  title: {
    color: '#FFF',
    fontSize: 18,
    fontWeight: 'bold',
    marginBottom: 16,
  },
  container: {
    marginBottom: 16,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginBottom: 8,
  },
  label: {
    color: '#AAA',
    fontSize: 14,
    fontWeight: '600',
  },
  value: {
    color: '#FFF',
    fontSize: 14,
    fontWeight: 'bold',
  },
  barBackground: {
    height: 8,
    backgroundColor: '#0F3460',
    borderRadius: 4,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    borderRadius: 4,
  },
});

export default ProtocolDistribution;
