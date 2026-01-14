import { Box, Typography, Card, CardContent, CardActionArea, Grid } from '@mui/material';
import { useNavigate } from 'react-router-dom';

const chatVariants = [
  { id: 'a', name: 'Classic', description: '左右吹き出し，角丸，落ち着いた配色' },
  { id: 'b', name: 'Modern', description: 'フラットデザイン，カラフル，アニメーション' },
  { id: 'c', name: 'Minimal', description: 'シンプル，モノトーン，余白重視' },
];

function Home() {
  const navigate = useNavigate();

  return (
    <Box sx={{ p: 4 }}>
      <Typography variant="h4" gutterBottom>
        Test Chatbot
      </Typography>
      <Typography variant="body1" color="text.secondary" sx={{ mb: 4 }}>
        チャット画面のバリエーションを選択してください
      </Typography>
      <Grid container spacing={3}>
        {chatVariants.map((variant) => (
          <Grid size={{ xs: 12, sm: 6, md: 4 }} key={variant.id}>
            <Card>
              <CardActionArea onClick={() => navigate(`/chat/${variant.id}`)}>
                <CardContent>
                  <Typography variant="h6" gutterBottom>
                    {variant.name}
                  </Typography>
                  <Typography variant="body2" color="text.secondary">
                    {variant.description}
                  </Typography>
                </CardContent>
              </CardActionArea>
            </Card>
          </Grid>
        ))}
      </Grid>
    </Box>
  );
}

export default Home;
