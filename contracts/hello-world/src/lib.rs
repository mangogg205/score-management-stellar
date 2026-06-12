#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Symbol, Map};

#[contract]
pub struct StudentScoreContract;

#[contractimpl]
impl StudentScoreContract {
    /// Khởi tạo một Map rỗng để lưu điểm sinh viên
    pub fn init(env: Env) {
        let scores: Map<Symbol, i32> = Map::new(&env);
        env.storage().instance().set(&Symbol::short("scores"), &scores);
    }

    /// Thêm hoặc cập nhật điểm cho sinh viên
    pub fn set_score(env: Env, student_id: Symbol, score: i32) {
        let mut scores: Map<Symbol, i32> = env
            .storage()
            .instance()
            .get(&Symbol::short("scores"))
            .unwrap_or(Map::new(&env));

        scores.set(student_id.clone(), score);
        env.storage().instance().set(&Symbol::short("scores"), &scores);
    }

    /// Lấy điểm của sinh viên theo ID
    pub fn get_score(env: Env, student_id: Symbol) -> Option<i32> {
        let scores: Map<Symbol, i32> = env
            .storage()
            .instance()
            .get(&Symbol::short("scores"))
            .unwrap_or(Map::new(&env));

        scores.get(student_id)
    }
}
