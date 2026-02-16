import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

const SoftwareClients = ({ data }) => {
  if (!data || data.length === 0) return null;
  
  const maxCount = data[0]?.node_count || 1;
  
  const getClientColor = (client) => {
    const name = (client || '').toLowerCase();
    if (name.includes('satoshi')) return '#F7931A';
    if (name.includes('knots')) return '#4CAF50';
    if (name.includes('btcd')) return '#9B59B6';
    if (name.includes('bch')) return '#3498DB';
    return '#888';
  };
  
  const formatClientName = (name) => {
    if (!name) return 'Unknown';
    // Truncar nombres muy largos
    if (name.length > 35) {
      return name.substring(0, 32) + '...';
    }
    return name;
  };
  
  return (
    <View style={styles.card}>
      <Text style={styles.title} numberOfLines={1} adjustsFontSizeToFit={true}>Top 10 Clients</Text>
      
      {data.slice(0, 10).map((item, index) => {
        const percentage = (item.node_count / maxCount) * 100;
        return (
          <View key={index} style={styles.row}>
            <View style={styles.rankContainer}>
              <Text style={styles.rank}>#{index + 1}</Text>
            </View>
            
            <View style={styles.info}>
              <View style={styles.header}>
                <Text 
                  style={[styles.clientName, { color: getClientColor(item.soft) }]}
                  numberOfLines={1}
                  ellipsizeMode="tail"
                >
                  {formatClientName(item.soft)}
                </Text>
                <Text style={styles.count}>{item.node_count?.toLocaleString()}</Text>
              </View>
              
              <View style={styles.barBackground}>
                <View 
                  style={[styles.barFill, { width: `${percentage}%` }]} 
                />
              </View>
            </View>
          </View>
        );
      })}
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
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: 12,
  },
  rankContainer: {
    width: 30,
    alignItems: 'center',
  },
  rank: {
    color: '#666',
    fontSize: 12,
    fontWeight: 'bold',
  },
  info: {
    flex: 1,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 6,
  },
  clientName: {
    fontSize: 13,
    fontWeight: '600',
    flex: 1,
    marginRight: 8,
  },
  count: {
    color: '#FFF',
    fontSize: 14,
    fontWeight: 'bold',
    minWidth: 50,
    textAlign: 'right',
  },
  barBackground: {
    height: 6,
    backgroundColor: '#0F3460',
    borderRadius: 3,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    backgroundColor: '#F7931A',
    borderRadius: 3,
  },
});

export default SoftwareClients;
