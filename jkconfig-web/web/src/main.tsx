/**
 * 应用入口
 *
 * React 应用入口点
 */

import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';

// 创建根元素并渲染
ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
