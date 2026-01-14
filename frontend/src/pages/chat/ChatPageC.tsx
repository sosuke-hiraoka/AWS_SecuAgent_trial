import { Box, Typography, IconButton, Tooltip } from '@mui/material';
import AddIcon from '@mui/icons-material/Add';
import { useChat } from '../../hooks/useChat';
import { MessageList } from '../../components/chat/MessageList';
import { MessageInput } from '../../components/chat/MessageInput';
import { variantCStyles } from '../../styles/variants';

const SCREEN_ID = 'chat_c';

function ChatPageC() {
  const { messages, isLoading, error, sendMessage, clearConversation } = useChat(SCREEN_ID);

  return (
    <Box sx={variantCStyles.container} className="chat-page-c">
      <Box sx={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', p: 3, borderBottom: '1px solid #eee' }}>
        <Typography variant="h6" sx={{ fontWeight: 300, letterSpacing: '0.1em' }} className="chat-title-c">
          MINIMAL
        </Typography>
        <Tooltip title="新しい会話">
          <IconButton onClick={clearConversation} sx={{ color: '#333' }} className="new-chat-button-c">
            <AddIcon />
          </IconButton>
        </Tooltip>
      </Box>
      {error && (
        <Box sx={{ p: 2, borderLeft: '2px solid #c62828', mx: 3, my: 2 }} className="error-message-c">
          <Typography variant="body2" color="error">{error.message}</Typography>
        </Box>
      )}
      <MessageList messages={messages} variant="c" />
      <MessageInput onSend={sendMessage} disabled={isLoading} variant="c" />
    </Box>
  );
}

export default ChatPageC;
