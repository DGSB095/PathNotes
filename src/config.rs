use std::env;

pub struct Config {
    pub addr: String,
    pub db_url: String,
}

impl Config
{
    pub fn load() -> Self {
        // Получаем порт из переменных окружения или ставим дефолт 3000
        let port = env::var("PORT").unwrap_or_else(|_| "8888".to_string())
            .parse::<u16>()
            .expect("PORT должен быть числом");

        // Получаем хост из переменных окружения или дефолт
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

        // Строка подключения к БД
        let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://mydb.sqlite".to_string());

        let addr = format!("{}:{}", host, port);

        Self { addr, db_url }
    }
}