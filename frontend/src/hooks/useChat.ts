import { useState, useCallback } from 'react';
import type { Message } from '../types/chat';
import { sendMessage as sendMessageApi, getConversation } from '../api/chat';

interface ChatState {
  conversationId: string | null;
  messages: Message[];
  isLoading: boolean;
  error: Error | null;
}

export function useChat(screenId: string) {
  const [state, setState] = useState<ChatState>({
    conversationId: null,
    messages: [],
    isLoading: false,
    error: null,
  });

  const sendMessage = useCallback(
    async (content: string) => {
      if (!content.trim()) return;

      setState((prev) => ({ ...prev, isLoading: true, error: null }));

      // 楽観的UI更新: ユーザーメッセージを即座に表示
      const tempUserMessage: Message = {
        id: `temp-${Date.now()}`,
        role: 'user',
        content,
        created_at: new Date().toISOString(),
      };

      setState((prev) => ({
        ...prev,
        messages: [...prev.messages, tempUserMessage],
      }));

      try {
        const response = await sendMessageApi({
          conversation_id: state.conversationId,
          screen_id: screenId,
          message: content,
        });

        setState((prev) => ({
          ...prev,
          conversationId: response.conversation_id,
          messages: [
            // 一時メッセージを実際のレスポンスで置き換え
            ...prev.messages.filter((m) => m.id !== tempUserMessage.id),
            { ...tempUserMessage, id: `user-${Date.now()}` },
            response.message,
          ],
          isLoading: false,
        }));
      } catch (error) {
        setState((prev) => ({
          ...prev,
          // エラー時は一時メッセージを削除
          messages: prev.messages.filter((m) => m.id !== tempUserMessage.id),
          isLoading: false,
          error: error instanceof Error ? error : new Error('Unknown error'),
        }));
      }
    },
    [screenId, state.conversationId]
  );

  const loadConversation = useCallback(async (id: string) => {
    setState((prev) => ({ ...prev, isLoading: true, error: null }));

    try {
      const conversation = await getConversation(id);
      setState({
        conversationId: conversation.id,
        messages: conversation.messages,
        isLoading: false,
        error: null,
      });
    } catch (error) {
      setState((prev) => ({
        ...prev,
        isLoading: false,
        error: error instanceof Error ? error : new Error('Unknown error'),
      }));
    }
  }, []);

  const clearConversation = useCallback(() => {
    setState({
      conversationId: null,
      messages: [],
      isLoading: false,
      error: null,
    });
  }, []);

  return {
    ...state,
    sendMessage,
    loadConversation,
    clearConversation,
  };
}
