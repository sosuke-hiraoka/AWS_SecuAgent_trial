export interface Message {
  id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  created_at: string;
}

export interface Conversation {
  id: string;
  screen_id: string;
  messages: Message[];
  created_at: string;
  updated_at: string;
}

export interface ConversationSummary {
  id: string;
  screen_id: string;
  message_count: number;
  created_at: string;
  updated_at: string;
}

export interface SendMessageRequest {
  conversation_id: string | null;
  screen_id: string;
  message: string;
}

export interface SendMessageResponse {
  conversation_id: string;
  message: Message;
}

export interface ConversationListResponse {
  conversations: ConversationSummary[];
}

export interface ErrorResponse {
  error: string;
}

export type ChatVariant = 'a' | 'b' | 'c';
