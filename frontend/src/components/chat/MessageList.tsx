import { useEffect, useRef } from 'react';
import { Box } from '@mui/material';
import type { Message, ChatVariant } from '../../types/chat';
import { MessageBubble } from './MessageBubble';
import { variantAStyles, variantBStyles, variantCStyles } from '../../styles/variants';

interface MessageListProps {
  messages: Message[];
  variant: ChatVariant;
}

export function MessageList({ messages, variant }: MessageListProps) {
  const bottomRef = useRef<HTMLDivElement>(null);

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

  // 新しいメッセージが追加されたら自動スクロール
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  return (
    <Box sx={styles.messageList} className={`message-list-${variant}`}>
      {messages.map((message) => (
        <MessageBubble key={message.id} message={message} variant={variant} />
      ))}
      <div ref={bottomRef} />
    </Box>
  );
}
