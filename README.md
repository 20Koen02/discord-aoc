# discord-aoc

A Discord bot for your private Advent of Code leaderboard. It lists up to 25 members by local score and includes their star counts.

## Setup

1. Create a Discord application with a bot and install it on your server.
2. Copy `example.env` to `.env` and fill in the required settings.
   - `DISCORD_TOKEN` is your Discord bot token.
   - `APPLICATION_ID` is your Discord application's ID.
   - `AOC_LB` is the number at the end of your private leaderboard URL.
   - `AOC_SESSION` is the value of the `session` cookie from an Advent of Code account that can view the leaderboard.
3. Start the bot with Docker Compose.

   ```sh
   docker compose up -d --build
   ```

Keep your bot token and session cookie private.

## Discord commands

- `/aoc` shows the current year's leaderboard in December and the previous year's leaderboard the rest of the year. The bot uses UTC.
- `/aoc year:2025` shows the leaderboard for a specific year.
- `/ping` checks whether the bot is responding.

## License

[MIT](LICENSE)
