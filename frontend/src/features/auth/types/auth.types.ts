/**
 * User shape returned by `GET /auth/me` and the login/register endpoints.
 * The backend serializes these fields as camelCase.
 */
export interface AuthUser {
  id: string;
  name: string;
  email: string;
  role: string;
  createdAt: string;
}
