/**
 * App 组件
 *
 * 应用根组件
 */

import React from 'react';
import { ThemeProvider, createTheme, CssBaseline } from '@mui/material';
import { ConfigEditor } from './ConfigEditor';

// 创建主题
const theme = createTheme({
  palette: {
    mode: 'light',
    primary: {
      main: '#1976d2',
    },
    secondary: {
      main: '#dc004e',
    },
  },
});

/**
 * App 根组件
 */
export const App: React.FC = () => {
  return (
    <ThemeProvider theme={theme}>
      <CssBaseline />
      <ConfigEditor />
    </ThemeProvider>
  );
};
