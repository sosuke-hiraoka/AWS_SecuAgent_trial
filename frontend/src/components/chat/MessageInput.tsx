import { useState, KeyboardEvent } from 'react';
import { Box, TextField, IconButton, CircularProgress } from '@mui/material';
import SendIcon from '@mui/icons-material/Send';
import type { ChatVariant } from '../../types/chat';
import { variantAStyles, variantBStyles, variantCStyles } from '../../styles/variants';

interface MessageInputProps {
  onSend: (content: string) => void;
  disabled?: boolean;
  variant: ChatVariant;
}

export function MessageInput({ onSend, disabled = false, variant }: MessageInputProps) {
  const [input, setInput] = useState('');

  const getStyles = () => {
    switch (variant) {
      case 'a':
        return variantAStyles;
      case 'b':
        return variantBStyles;
      case 'c':
        return variantCStyles;
    }
  };

  const styles = getStyles();

  const handleSend = () => {
    if (input.trim() && !disabled) {
      onSend(input.trim());
      setInput('');
    }
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    // IME変換中は送信しない
    if (e.nativeEvent.isComposing) return;

    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  return (
    <Box sx={styles.inputContainer} className={`message-input-${variant}`}>
      <TextField
        fullWidth
        multiline
        maxRows={4}
        value={input}
        onChange={(e) => setInput(e.target.value)}
        onKeyDown={handleKeyDown}
        placeholder="メッセージを入力..."
        disabled={disabled}
        sx={styles.textField}
        className={`text-field-${variant}`}
      />
      <IconButton
        onClick={handleSend}
        disabled={disabled || !input.trim()}
        color="primary"
        sx={styles.sendButton}
        className={`send-button-${variant}`}
      >
        {disabled ? <CircularProgress size={24} /> : <SendIcon />}
      </IconButton>
    </Box>
  );
}
