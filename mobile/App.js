import React from 'react';
import { View, ActivityIndicator, StyleSheet } from 'react-native';
import { NavigationContainer, DarkTheme, DefaultTheme } from '@react-navigation/native';
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs';
import { createStackNavigator } from '@react-navigation/stack';
import { Ionicons } from '@expo/vector-icons';
import { StatusBar } from 'expo-status-bar';
import { useFonts } from 'expo-font';

import DashboardScreen from './src/screens/DashboardScreen';
import NodeListScreen from './src/screens/NodeListScreen';
import NodeDetailScreen from './src/screens/NodeDetailScreen';
import CheckNodeScreen from './src/screens/CheckNodeScreen';
import DecentralizationScreen from './src/screens/DecentralizationScreen';
import SoftwareScreen from './src/screens/SoftwareScreen';
import MyNodesScreen from './src/screens/MyNodesScreen';
import MethodologyScreen from './src/screens/MethodologyScreen';
import BlocksScreen from './src/screens/BlocksScreen';
import { FavoritesProvider } from './src/services/FavoritesContext';
import { ThemeProvider, useTheme } from './src/theme';

const Stack = createStackNavigator();
const Tab = createBottomTabNavigator();

function stackScreenOptions(theme) {
  return {
    headerStyle: {
      backgroundColor: theme.colors.surface,
    },
    headerTintColor: theme.colors.ink,
    headerTitleStyle: {
      ...theme.typography.section,
    },
  };
}

function NetworkStack() {
  const theme = useTheme();
  return (
    <Stack.Navigator
      initialRouteName="Dashboard"
      screenOptions={stackScreenOptions(theme)}
    >
      <Stack.Screen
        name="Dashboard"
        component={DashboardScreen}
        options={{
          headerShown: false
        }}
      />
      <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
      <Stack.Screen name="Blocks" component={BlocksScreen} options={{ title: 'Blocks' }} />
      <Stack.Screen
        name="Methodology"
        component={MethodologyScreen}
        options={{ title: 'How Crawly measures' }}
      />
    </Stack.Navigator>
  );
}

function ExploreStack() {
  const theme = useTheme();
  return (
    <Stack.Navigator
      initialRouteName="NodeList"
      screenOptions={stackScreenOptions(theme)}
    >
      <Stack.Screen name="NodeList" component={NodeListScreen} options={{ title: 'Nodes' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
    </Stack.Navigator>
  );
}

function SoftwareStack() {
  const theme = useTheme();
  return (
    <Stack.Navigator
      initialRouteName="Software"
      screenOptions={stackScreenOptions(theme)}
    >
      <Stack.Screen name="Software" component={SoftwareScreen} options={{ title: 'Software' }} />
    </Stack.Navigator>
  );
}

function DecentralizationStack() {
  const theme = useTheme();
  return (
    <Stack.Navigator
      initialRouteName="Decentralization"
      screenOptions={stackScreenOptions(theme)}
    >
      <Stack.Screen name="Decentralization" component={DecentralizationScreen} options={{ title: 'Decentralization' }} />
    </Stack.Navigator>
  );
}

function MyNodesStack() {
  const theme = useTheme();
  return (
    <Stack.Navigator
      initialRouteName="MyNodes"
      screenOptions={stackScreenOptions(theme)}
    >
      <Stack.Screen name="MyNodes" component={MyNodesScreen} options={{ title: 'My Nodes' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
      <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
    </Stack.Navigator>
  );
}

function tabIconStyle(theme) {
  return { alignItems: 'center', justifyContent: 'center' };
}

function TabBarDot({ theme, focused }) {
  return (
    <View
      style={[
        styles.tabDot,
        { backgroundColor: focused ? theme.colors.signal : 'transparent' },
      ]}
    />
  );
}

function Tabs() {
  const theme = useTheme();
  return (
    <Tab.Navigator
      screenOptions={{
        headerShown: false,
        tabBarStyle: {
          backgroundColor: theme.colors.surface,
          borderTopWidth: 1,
          borderTopColor: theme.colors.line,
        },
        tabBarActiveTintColor: theme.colors.ink,
        tabBarInactiveTintColor: theme.colors.ink2,
        tabBarLabelStyle: {
          fontFamily: theme.fonts.medium,
          fontSize: 11,
        },
        tabBarShowLabel: true,
      }}
    >
      <Tab.Screen
        name="Network"
        component={NetworkStack}
        options={{
          title: 'Network',
          tabBarIcon: ({ focused, color, size }) => (
            <View style={tabIconStyle(theme)}>
              <Ionicons name={focused ? 'pulse' : 'pulse-outline'} size={size} color={color} />
              <TabBarDot theme={theme} focused={focused} />
            </View>
          ),
        }}
      />
      <Tab.Screen
        name="Software"
        component={SoftwareStack}
        options={{
          title: 'Software',
          tabBarIcon: ({ focused, color, size }) => (
            <View style={tabIconStyle(theme)}>
              <Ionicons name={focused ? 'code-slash' : 'code-slash-outline'} size={size} color={color} />
              <TabBarDot theme={theme} focused={focused} />
            </View>
          ),
        }}
      />
      <Tab.Screen
        name="Explore"
        component={ExploreStack}
        options={{
          title: 'Explore',
          tabBarIcon: ({ focused, color, size }) => (
            <View style={tabIconStyle(theme)}>
              <Ionicons name={focused ? 'search' : 'search-outline'} size={size} color={color} />
              <TabBarDot theme={theme} focused={focused} />
            </View>
          ),
        }}
      />
      <Tab.Screen
        name="Decentralization"
        component={DecentralizationStack}
        options={{
          title: 'Map',
          tabBarIcon: ({ focused, color, size }) => (
            <View style={tabIconStyle(theme)}>
              <Ionicons name={focused ? 'earth' : 'earth-outline'} size={size} color={color} />
              <TabBarDot theme={theme} focused={focused} />
            </View>
          ),
        }}
      />
      <Tab.Screen
        name="My Nodes"
        component={MyNodesStack}
        options={{
          title: 'My Nodes',
          tabBarIcon: ({ focused, color, size }) => (
            <View style={tabIconStyle(theme)}>
              <Ionicons name={focused ? 'star' : 'star-outline'} size={size} color={color} />
              <TabBarDot theme={theme} focused={focused} />
            </View>
          ),
        }}
      />
    </Tab.Navigator>
  );
}

function AppContent() {
  const theme = useTheme();
  const navTheme = {
    ...(theme.dark ? DarkTheme : DefaultTheme),
    colors: {
      ...(theme.dark ? DarkTheme.colors : DefaultTheme.colors),
      background: theme.colors.paper,
      card: theme.colors.surface,
      text: theme.colors.ink,
      border: theme.colors.line,
      primary: theme.colors.signal,
    },
  };

  return (
    <FavoritesProvider>
      <NavigationContainer theme={navTheme}>
        <StatusBar style={theme.dark ? 'light' : 'dark'} />
        <Tabs />
      </NavigationContainer>
    </FavoritesProvider>
  );
}

function FontLoading() {
  const theme = useTheme();
  return (
    <View style={[styles.loading, { backgroundColor: theme.colors.paper }]}>
      <ActivityIndicator color={theme.colors.signal} />
    </View>
  );
}

export default function App() {
  const [fontsLoaded] = useFonts({
    'Barlow-Regular': require('./assets/fonts/Barlow-Regular.ttf'),
    'Barlow-Medium': require('./assets/fonts/Barlow-Medium.ttf'),
    'Barlow-SemiBold': require('./assets/fonts/Barlow-SemiBold.ttf'),
    'BarlowCondensed-Bold': require('./assets/fonts/BarlowCondensed-Bold.ttf'),
    'BarlowSemiCondensed-SemiBold': require('./assets/fonts/BarlowSemiCondensed-SemiBold.ttf'),
  });

  return (
    <ThemeProvider>
      {fontsLoaded ? <AppContent /> : <FontLoading />}
    </ThemeProvider>
  );
}

const styles = StyleSheet.create({
  loading: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  tabDot: {
    width: 4,
    height: 4,
    borderRadius: 2,
    marginTop: 3,
  },
});