import { createAsyncThunk } from '@reduxjs/toolkit';
import { useDispatch } from 'react-redux';
export const createAppThunk = createAsyncThunk.withTypes<{ state: any }>();
export const useAppDispatch = () => useDispatch<any>();
