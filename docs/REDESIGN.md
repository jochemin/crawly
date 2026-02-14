# Crawly App Redesign 2026

## Referencia
https://bitcoin.clarkmoody.com/dashboard/
- Estilo: Dashboard profesional, oscuro/claro, datos en tiempo real
- Cards grandes con números prominentes
- Gráficos limpios sin clutter
- Filtros de tiempo intuitivos

## Paleta de Colores
- **Primario:** #F7931A (Bitcoin Orange)
- **Fondo oscuro:** #1A1A2E / #16213E
- **Cards:** #0F3460 / #1F4068
- **Texto:** #FFFFFF / #EAEAEA
- **Acento:** #E94560 (Rojo advertencia)
- **Éxito:** #4CAF50

## Estructura Dashboard

### Header
- Logo Crawly (icono existente)
- Última actualización
- Indicador de conexión

### Sección 1: Stats Principales (Big Cards)
```
┌─────────────────────────────────────────┐
│  LISTENING NODES       TOTAL NODES     │
│  ┌─────────────┐      ┌─────────────┐  │
│  │   31,071    │      │   163,446   │  │
│  │    ↑ 2.3%   │      │    ↑ 1.1%   │  │
│  └─────────────┘      └─────────────┘  │
└─────────────────────────────────────────┘
```

### Sección 2: Distribución por Protocolo
- IPv4 / IPv6 / Tor / I2P
- Visualización tipo "progress bars" o dona

### Sección 3: Gráfico Histórico
- Línea suave con área bajo la curva
- Filtros: 24h | 1W | 1M | 1Y | ALL
- Tooltip al tocar

### Sección 4: Top Software
- Lista ordenada con barras de progreso
- Satoshi / Knots / otros

### Sección 5: BIP110 Signal
- Card destacada (feature especial)

## APIs Necesarias

### Backend - Nuevos endpoints:
1. `GET /api/dashboard` - Datos agregados para dashboard
   ```json
   {
     "stats": {
       "listening_nodes": 31071,
       "total_nodes": 163446,
       "change_24h": {"listening": 234, "total": 1024}
     },
     "protocols": {
       "ipv4": 11119, "ipv6": 2311, "tor": 17060, "i2p": 45
     },
     "bip110": 30
   }
   ```

2. `GET /api/history?range=24h|1w|1m|1y|all`
   - Optimizado para gráficos
   - Datos agregados (promedios por hora/día)

## Componentes React Native

### Nuevos componentes:
- `BigStatCard` - Números grandes con trend
- `ProtocolBar` - Barras de distribución
- `TimeFilter` - Botones de filtro 24h/1w/1m/1y/all
- `AreaChart` - Gráfico de área (reemplaza LineChart)
- `SoftwareList` - Lista con barras de progreso

## Iconos y Assets
- **NO MODIFICAR** icon.png ni adaptive-icon.png
- Splash screen: mantener existente

## Responsive
- Mobile-first
- Cards en grid 2x2
- Scroll vertical suave
