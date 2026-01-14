import { Box, Typography, IconButton, Tooltip } from '@mui/material';
import AddIcon from '@mui/icons-material/Add';
import { useChat } from '../../hooks/useChat';
import { MessageList } from '../../components/chat/MessageList';
import { MessageInput } from '../../components/chat/MessageInput';
import { variantAStyles } from '../../styles/variants';

const SCREEN_ID = 'chat_a';

function ChatPageA() {
  const { messages, isLoading, error, sendMessage, clearConversation } = useChat(SCREEN_ID);

  return (
    <Box sx={variantAStyles.container} className="chat-page-a">
      <Box sx={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', p: 2, borderBottom: '1px solid #e0e0e0' }}>
        <Typography variant="h6" className="chat-title-a">
          Classic Chat
        </Typography>
        <Tooltip title="新しい会話">
          <IconButton onClick={clearConversation} className="new-chat-button-a">
            <AddIcon />
          </IconButton>
        </Tooltip>
      </Box>
      {error && (
        <Box sx={{ p: 2, backgroundColor: '#ffebee', color: '#c62828' }} className="error-message-a">
          <Typography variant="body2">{error.message}</Typography>
        </Box>
      )}
      <MessageList messages={messages} variant="a" />
      <MessageInput onSend={sendMessage} disabled={isLoading} variant="a" />
    </Box>
  );
}

export default ChatPageA;
