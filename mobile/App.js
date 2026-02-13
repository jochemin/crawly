import React from 'react';
import { View, Text, StyleSheet, ScrollView } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

// Build de prueba ultra-simple - sin navegación
export default function App() {
  return (
    <SafeAreaView style={styles.container}>
      <ScrollView>
        <Text style={styles.title}>🐛 CRAWLY DEBUG</Text>
        <Text style={styles.subtitle}>Si ves esto, el crash es de Navigation</Text>
        
        <View style={styles.section}>
          <Text style={styles.label}>Versiones:</Text>
          <Text>Expo: 54.0.33</Text>
          <Text>React Native: 0.81.5</Text>
          <Text>React: 19.1.0</Text>
        </View>

        <View style={styles.section}>
          <Text style={styles.label}>Prueba:</Text>
          <Text>Si esta pantalla carga bien, el problema está en react-navigation o sus dependencias nativas.</Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#f5f5f5',
    padding: 20,
  },
  title: {
    fontSize: 28,
    fontWeight: 'bold',
    textAlign: 'center',
    marginTop: 40,
    marginBottom: 10,
    color: '#2C2C2C',
  },
  subtitle: {
    fontSize: 16,
    textAlign: 'center',
    color: '#666',
    marginBottom: 40,
  },
  section: {
    backgroundColor: 'white',
    padding: 20,
    borderRadius: 12,
    marginBottom: 20,
    elevation: 2,
  },
  label: {
    fontSize: 18,
    fontWeight: 'bold',
    marginBottom: 10,
    color: '#333',
  },
});
