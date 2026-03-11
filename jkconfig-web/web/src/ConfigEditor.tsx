/**
 * 配置编辑器组件
 *
 * 使用 @rjsf/mui 和 Material UI 实现配置编辑
 */

import React, { useState, useEffect, useCallback } from 'react';
import {
  Box,
  Container,
  Typography,
  Button,
  CircularProgress,
  Alert,
  AppBar,
  Toolbar,
  Snackbar,
  Paper,
} from '@mui/material';
import { Save } from '@mui/icons-material';
import { Form } from '@rjsf/mui';
import validator from '@rjsf/validator-ajv8';

import * as api from './api/client';
import { JsonSchema, ConfigData } from './types/schema';

/**
 * 配置编辑器主组件
 */
export const ConfigEditor: React.FC = () => {
  const [schema, setSchema] = useState<JsonSchema | null>(null);
  const [config, setConfig] = useState<ConfigData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [hasUnsavedChanges, setHasUnsavedChanges] = useState(false);

  // 加载初始数据
  useEffect(() => {
    const loadData = async () => {
      try {
        setLoading(true);
        const [schemaResponse, configResponse] = await Promise.all([
          api.getSchema(),
          api.getConfig(),
        ]);

        if (schemaResponse.success && schemaResponse.data) {
          setSchema(schemaResponse.data as JsonSchema);
        } else {
          throw new Error(schemaResponse.error || 'Failed to load schema');
        }

        if (configResponse.success) {
          setConfig((configResponse.data as ConfigData) || {});
        }
      } catch (err) {
        setError(err instanceof Error ? err.message : 'Unknown error');
      } finally {
        setLoading(false);
      }
    };

    loadData();
  }, []);

  // 处理配置变更
  const handleChange = useCallback((data: any) => {
    setConfig(data.formData || data);
    setHasUnsavedChanges(true);
  }, []);

  // 处理保存
  const handleSave = useCallback(async () => {
    if (!config) return;

    try {
      // 先更新到服务器
      const updateResponse = await api.updateConfig(config);
      if (!updateResponse.success) {
        throw new Error(updateResponse.error || 'Failed to update config');
      }

      // 然后保存到文件
      const saveResponse = await api.saveConfig();
      if (!saveResponse.success) {
        throw new Error(saveResponse.error || 'Failed to save config');
      }

      setHasUnsavedChanges(false);
      setSuccessMessage('配置已保存');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error');
    }
  }, [config]);

  // 关闭错误提示
  const handleCloseError = useCallback(() => {
    setError(null);
  }, []);

  // 关闭成功提示
  const handleCloseSuccess = useCallback(() => {
    setSuccessMessage(null);
  }, []);

  if (loading) {
    return (
      <Box
        display="flex"
        justifyContent="center"
        alignItems="center"
        minHeight="100vh"
      >
        <CircularProgress />
      </Box>
    );
  }

  if (error) {
    return (
      <Container maxWidth="md" sx={{ mt: 4 }}>
        <Alert severity="error">{error}</Alert>
      </Container>
    );
  }

  if (!schema) {
    return (
      <Container maxWidth="md" sx={{ mt: 4 }}>
        <Alert severity="warning">Schema not loaded</Alert>
      </Container>
    );
  }

  return (
    <Box sx={{ flexGrow: 1, minHeight: '100vh', bgcolor: '#f5f5f5' }}>
      <AppBar position="static">
        <Toolbar>
          <Typography variant="h6" component="div" sx={{ flexGrow: 1 }}>
            jkconfig-web - 配置编辑器
          </Typography>
          <Button
            color="inherit"
            startIcon={<Save />}
            onClick={handleSave}
            disabled={!hasUnsavedChanges}
          >
            保存
          </Button>
        </Toolbar>
      </AppBar>

      <Container maxWidth="lg" sx={{ mt: 4, mb: 4 }}>
        <Paper elevation={2}>
          <Box p={3}>
            <Typography variant="h5" gutterBottom>
              {schema.title || '配置编辑'}
            </Typography>
            {schema.description && (
              <Typography variant="body2" color="textSecondary" paragraph>
                {schema.description}
              </Typography>
            )}
            <Form
              schema={schema}
              formData={config}
              onChange={handleChange}
              onSubmit={() => handleSave()}
              validator={validator}
              liveValidate
              uiSchema={{ 'ui:submitButtonOptions': { norender: true } }}
            />
          </Box>
        </Paper>
      </Container>

      <Snackbar open={!!error} autoHideDuration={6000} onClose={handleCloseError}>
        <Alert onClose={handleCloseError} severity="error">
          {error}
        </Alert>
      </Snackbar>

      <Snackbar
        open={!!successMessage}
        autoHideDuration={3000}
        onClose={handleCloseSuccess}
      >
        <Alert onClose={handleCloseSuccess} severity="success">
          {successMessage}
        </Alert>
      </Snackbar>
    </Box>
  );
};
