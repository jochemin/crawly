# Crawly App Redesign - Estado Actual

## Rama de Trabajo
`crawly/march-fixes` (commits listos para push)

## Cambios Realizados

### Frontend (Mobile)

#### Nuevos Componentes:
1. **BigStatCard.js** - Cards grandes con números destacados
   - Soporte para cambios (↑↓) con colores
   - Bordes coloreados por categoría
   - Formato de números con separadores de miles

2. **TimeFilter.js** - Filtro de tiempo estilo toggle
   - 24H | 1W | 1M | 1Y | ALL
   - Activo: Bitcoin Orange (#F7931A)
   - Inactivo: Gris oscuro

3. **ProtocolDistribution.js** - Distribución por protocolo
   - Barras de progreso horizontales
   - IPv4 (azul), IPv6 (morado), Tor (púrpura), I2P (rojo)
   - Porcentajes automáticos

#### Nuevo DashboardScreen.js:
- Tema oscuro profesional
- Header con logo "Crawly" en Bitcoin Orange
- Stats principales en grid 2x2
- Gráfico de líneas histórico
- Card destacada para BIP110

### Paleta de Colores Aplicada
- **Fondo:** #1A1A2E (azul noche oscuro)
- **Cards:** #1F4068 (azul profundo)
- **Acento:** #F7931A (Bitcoin Orange)
- **Éxito:** #4CAF50 (verde)
- **Texto:** Blanco/gris claro

### Backend (Pendiente)
Para completar el rediseño se necesitan:

1. **GET /api/dashboard** - Endpoint agregado
   ```json
   {
     "listening_nodes": 31071,
     "total_nodes": 163446,
     "change_24h": {"listening": 234, "total": 1024},
     "protocols": {"ipv4": 11119, "ipv6": 2311, "tor": 17060, "i2p": 0},
     "bip110": 30
   }
   ```

2. **GET /api/history?range=** - Optimizado
   - Agregación por período (no todos los puntos)
   - Soporte para 24h, 1w, 1m, 1y, all

3. **Contador I2P** - Añadir a la base de datos
   - Tabla/campo para nodos I2P
   - Actualizar take_hourly_snapshot()

## Iconos y Assets
- ✅ **NO MODIFICADOS** - icon.png y adaptive-icon.png intactos
- ✅ Splash screen sin cambios
- ✅ Logo "Crawly" en texto (no reemplaza icono)

## Próximos Pasos (para Marzo)

1. **Push cambios frontend:**
   ```bash
   git push origin crawly/march-fixes
   ```

2. **Implementar APIs backend** (en dev/test)

3. **Build con EAS:**
   ```bash
   cd mobile/
   npx eas build --platform android --profile production
   ```

## Referencia Visual
Estilo inspirado en: https://bitcoin.clarkmoody.com/dashboard/
- Dashboard profesional oscuro
- Datos en tiempo real prominentes
- Filtros intuitivos
- Sin clutter visual
