import { Box, Typography, IconButton, Tooltip } from '@mui/material';
import AddIcon from '@mui/icons-material/Add';
import { useChat } from '../../hooks/useChat';
import { MessageList } from '../../components/chat/MessageList';
import { MessageInput } from '../../components/chat/MessageInput';
import { variantBStyles } from '../../styles/variants';

const SCREEN_ID = 'chat_b';

function ChatPageB() {
  const { messages, isLoading, error, sendMessage, clearConversation } = useChat(SCREEN_ID);

  return (
    <Box sx={variantBStyles.container} className="chat-page-b">
      <Box sx={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', p: 2 }}>
        <Typography variant="h6" sx={{ color: 'white', fontWeight: 600 }} className="chat-title-b">
          Modern Chat
        </Typography>
        <Tooltip title="新しい会話">
          <IconButton onClick={clearConversation} sx={{ color: 'white' }} className="new-chat-button-b">
            <AddIcon />
          </IconButton>
        </Tooltip>
      </Box>
      {error && (
        <Box sx={{ p: 2, backgroundColor: 'rgba(255,255,255,0.9)', color: '#c62828', mx: 2, borderRadius: 2 }} className="error-message-b">
          <Typography variant="body2">{error.message}</Typography>
        </Box>
      )}
      <MessageList messages={messages} variant="b" />
      <MessageInput onSend={sendMessage} disabled={isLoading} variant="b" />
    </Box>
  );
}

export default ChatPageB;
