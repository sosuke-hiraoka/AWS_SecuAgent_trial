import { Box, Typography } from '@mui/material';
import type { Message, ChatVariant } from '../../types/chat';
import { variantAStyles, variantBStyles, variantCStyles } from '../../styles/variants';

interface MessageBubbleProps {
  message: Message;
  variant: ChatVariant;
}

export function MessageBubble({ message, variant }: MessageBubbleProps) {
  const isUser = message.role === 'user';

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

  return (
    <Box
      sx={isUser ? styles.userBubble : styles.assistantBubble}
      className={`message-bubble-${variant} ${isUser ? 'user' : 'assistant'}`}
    >
      <Typography variant="body1" component="div" sx={{ whiteSpace: 'pre-wrap' }}>
        {message.content}
      </Typography>
    </Box>
  );
}
