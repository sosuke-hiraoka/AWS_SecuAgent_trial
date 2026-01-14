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

export const variantCStyles: VariantStyles = {
  container: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    backgroundColor: '#fafafa',
  },
  messageList: {
    flex: 1,
    overflow: 'auto',
    padding: 4,
    display: 'flex',
    flexDirection: 'column',
    gap: 3,
  },
  userBubble: {
    alignSelf: 'flex-end',
    backgroundColor: '#333',
    color: 'white',
    borderRadius: '4px',
    padding: '16px 20px',
    maxWidth: '60%',
    wordBreak: 'break-word',
    fontSize: '0.95rem',
    lineHeight: 1.6,
  },
  assistantBubble: {
    alignSelf: 'flex-start',
    backgroundColor: 'transparent',
    color: '#333',
    borderLeft: '2px solid #333',
    padding: '16px 20px',
    maxWidth: '70%',
    wordBreak: 'break-word',
    fontSize: '0.95rem',
    lineHeight: 1.6,
  },
  inputContainer: {
    display: 'flex',
    alignItems: 'flex-end',
    gap: 2,
    padding: 3,
    borderTop: '1px solid #eee',
    backgroundColor: '#fff',
  },
  textField: {
    '& .MuiOutlinedInput-root': {
      borderRadius: '2px',
      '& fieldset': {
        borderColor: '#ddd',
      },
      '&:hover fieldset': {
        borderColor: '#333',
      },
      '&.Mui-focused fieldset': {
        borderColor: '#333',
        borderWidth: '1px',
      },
    },
  },
  sendButton: {
    backgroundColor: '#333',
    color: 'white',
    borderRadius: '2px',
    '&:hover': {
      backgroundColor: '#555',
    },
    '&:disabled': {
      backgroundColor: '#ccc',
    },
  },
};
