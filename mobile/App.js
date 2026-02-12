import React, { Component } from 'react';
import { View, Text, ScrollView, Image, StyleSheet } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { createStackNavigator } from '@react-navigation/stack';
import DashboardScreen from './src/screens/DashboardScreen';
import { StatusBar } from 'expo-status-bar';

import NodeListScreen from './src/screens/NodeListScreen';
import NodeDetailScreen from './src/screens/NodeDetailScreen';
import CheckNodeScreen from './src/screens/CheckNodeScreen';

const Stack = createStackNavigator();

// Error Boundary to catch and display errors
class ErrorBoundary extends Component {
  constructor(props) {
    super(props);
    this.state = { hasError: false, error: null, errorInfo: null };
  }

  static getDerivedStateFromError(error) {
    return { hasError: true, error };
  }

  componentDidCatch(error, errorInfo) {
    this.setState({ errorInfo });
    console.error('APP CRASH:', error);
    console.error('STACK:', errorInfo?.componentStack);
  }

  render() {
    if (this.state.hasError) {
      return (
        <View style={styles.errorContainer}>
          <Text style={styles.errorTitle}>🐛 APP CRASHED</Text>
          <ScrollView style={styles.scrollView}>
            <Text style={styles.errorText}>
              ERROR: {this.state.error?.toString()}
            </Text>
            <Text style={styles.stackText}>
              {this.state.errorInfo?.componentStack}
            </Text>
          </ScrollView>
        </View>
      );
    }
    return this.props.children;
  }
}

export default function App() {
  return (
    <ErrorBoundary>
      <NavigationContainer>
        <StatusBar style="auto" />
        <Stack.Navigator
          initialRouteName="Dashboard"
          screenOptions={{
            headerStyle: {
              backgroundColor: '#2C2C2C',
            },
            headerTintColor: '#fff',
            headerTitleStyle: {
              fontWeight: 'bold',
            },
          }}
        >
          <Stack.Screen
            name="Dashboard"
            component={DashboardScreen}
            options={{
              headerTitle: () => (
                <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', width: '100%' }}>
                  <Image
                    source={require('./assets/crawly_transparent.png')}
                    style={{ width: 30, height: 30, borderRadius: 5 }}
                  />
                  <Text style={{ color: '#fff', fontSize: 20, fontWeight: 'bold' }}>Crawly</Text>
                  <Image
                    source={require('./assets/crawly_transparent.png')}
                    style={{ width: 30, height: 30, borderRadius: 5 }}
                  />
                </View>
              ),
              headerTitleAlign: 'center',
              headerTitleContainerStyle: { width: '100%' },
              title: 'Crawly'
            }}
          />
          <Stack.Screen name="NodeList" component={NodeListScreen} options={{ title: 'Nodes' }} />
          <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
          <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
        </Stack.Navigator>
      </NavigationContainer>
    </ErrorBoundary>
  );
}

const styles = StyleSheet.create({
  errorContainer: {
    flex: 1,
    backgroundColor: '#ff4444',
    padding: 20,
    justifyContent: 'center',
  },
  errorTitle: {
    fontSize: 24,
    fontWeight: 'bold',
    color: 'white',
    textAlign: 'center',
    marginBottom: 20,
  },
  scrollView: {
    backgroundColor: 'white',
    borderRadius: 10,
    padding: 15,
  },
  errorText: {
    fontSize: 16,
    color: '#d00',
    fontWeight: 'bold',
    marginBottom: 10,
  },
  stackText: {
    fontSize: 12,
    color: '#333',
    fontFamily: 'monospace',
  },
});
