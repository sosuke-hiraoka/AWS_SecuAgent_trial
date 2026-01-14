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

export const variantAStyles: VariantStyles = {
  container: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    background: 'linear-gradient(to bottom, #f5f5f5, #e0e0e0)',
  },
  messageList: {
    flex: 1,
    overflow: 'auto',
    padding: 2,
    display: 'flex',
    flexDirection: 'column',
    gap: 1.5,
  },
  userBubble: {
    alignSelf: 'flex-end',
    backgroundColor: '#1976d2',
    color: 'white',
    borderRadius: '18px 18px 4px 18px',
    padding: '12px 16px',
    maxWidth: '70%',
    wordBreak: 'break-word',
  },
  assistantBubble: {
    alignSelf: 'flex-start',
    backgroundColor: '#ffffff',
    color: '#333',
    borderRadius: '18px 18px 18px 4px',
    padding: '12px 16px',
    maxWidth: '70%',
    wordBreak: 'break-word',
    boxShadow: '0 1px 2px rgba(0,0,0,0.1)',
  },
  inputContainer: {
    display: 'flex',
    alignItems: 'flex-end',
    gap: 1,
    padding: 2,
    backgroundColor: '#ffffff',
    borderTop: '1px solid #e0e0e0',
  },
  textField: {
    '& .MuiOutlinedInput-root': {
      borderRadius: '24px',
      backgroundColor: '#f5f5f5',
    },
  },
  sendButton: {
    backgroundColor: '#1976d2',
    color: 'white',
    '&:hover': {
      backgroundColor: '#1565c0',
    },
    '&:disabled': {
      backgroundColor: '#bdbdbd',
    },
  },
};
