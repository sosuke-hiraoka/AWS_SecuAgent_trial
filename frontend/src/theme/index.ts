import { createTheme, Theme } from '@mui/material/styles';
import { lightTheme } from './light';
import { darkTheme } from './dark';

export const themes: Record<'light' | 'dark', Theme> = {
  light: createTheme(lightTheme),
  dark: createTheme(darkTheme),
};
