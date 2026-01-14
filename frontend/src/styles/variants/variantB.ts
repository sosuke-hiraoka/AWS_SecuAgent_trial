import type { SxProps, Theme } from '@mui/material/styles';

interface VariantStyles {
  container: SxProps<Theme>;
  messageList: SxProps<Theme>;
  userBubble: SxProps<Theme>;
  assistantBubble: SxProps<Theme>;
  inputContainer: SxProps<Theme>;
  textField: SxProps<Theme>;
  sendButton: SxProps<Theme>;
}

export const variantBStyles: VariantStyles = {
  container: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)',
  },
  messageList: {
    flex: 1,
    overflow: 'auto',
    padding: 2,
    display: 'flex',
    flexDirection: 'column',
    gap: 2,
  },
  userBubble: {
    alignSelf: 'flex-end',
    background: 'linear-gradient(135deg, #f093fb 0%, #f5576c 100%)',
    color: 'white',
    borderRadius: '20px',
    padding: '14px 20px',
    maxWidth: '75%',
    wordBreak: 'break-word',
    boxShadow: '0 4px 15px rgba(0,0,0,0.2)',
    transition: 'transform 0.2s ease',
    '&:hover': {
      transform: 'scale(1.02)',
    },
  },
  assistantBubble: {
    alignSelf: 'flex-start',
    background: 'rgba(255, 255, 255, 0.95)',
    color: '#333',
    borderRadius: '20px',
    padding: '14px 20px',
    maxWidth: '75%',
    wordBreak: 'break-word',
    boxShadow: '0 4px 15px rgba(0,0,0,0.15)',
    transition: 'transform 0.2s ease',
    '&:hover': {
      transform: 'scale(1.02)',
    },
  },
  inputContainer: {
    display: 'flex',
    alignItems: 'flex-end',
    gap: 1,
    padding: 2,
    background: 'rgba(255, 255, 255, 0.9)',
    backdropFilter: 'blur(10px)',
  },
  textField: {
    '& .MuiOutlinedInput-root': {
      borderRadius: '25px',
      backgroundColor: 'white',
      '& fieldset': {
        borderColor: '#667eea',
      },
      '&:hover fieldset': {
        borderColor: '#764ba2',
      },
    },
  },
  sendButton: {
    background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)',
    color: 'white',
    borderRadius: '50%',
    width: 48,
    height: 48,
    '&:hover': {
      background: 'linear-gradient(135deg, #5a6fd6 0%, #6a4190 100%)',
    },
    '&:disabled': {
      background: '#ccc',
    },
  },
};
