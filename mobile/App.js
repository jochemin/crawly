import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

// Test ultra minimalista
export default function App() {
  return (
    <View style={styles.container}>
      <Text style={styles.title}>CRAWLY v13</Text>
      <Text>Si ves esto, funciona Expo SDK 50</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: '#f5f5f5',
  },
  title: {
    fontSize: 24,
    fontWeight: 'bold',
    color: '#2C2C2C',
  },
});
