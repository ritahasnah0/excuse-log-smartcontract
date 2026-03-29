#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Excuse {
    pub id: u64,
    pub text: String,
    pub category: String, // e.g., "Work", "Social", "Lateness"
    pub created_at: u64,
}

const EXCUSE_DATA: Symbol = symbol_short!("EXC_DATA");

#[contract]
pub struct ExcuseLogContract;

#[contractimpl]
impl ExcuseLogContract {
    /// Log a new excuse
    pub fn add_excuse(env: Env, text: String, category: String) -> u64 {
        let mut excuses: Vec<Excuse> = env.storage().instance().get(&EXCUSE_DATA).unwrap_or(Vec::new(&env));
        
        let id = env.prng().gen::<u64>();
        let excuse = Excuse {
            id,
            text,
            category,
            created_at: env.ledger().timestamp(),
        };
        
        excuses.push_back(excuse);
        env.storage().instance().set(&EXCUSE_DATA, &excuses);
        
        id
    }

    /// Get all logged excuses
    pub fn get_all_excuses(env: Env) -> Vec<Excuse> {
        env.storage().instance().get(&EXCUSE_DATA).unwrap_or(Vec::new(&env))
    }

    /// Filter excuses by category
    pub fn get_excuses_by_category(env: Env, category: String) -> Vec<Excuse> {
        let excuses: Vec<Excuse> = env.storage().instance().get(&EXCUSE_DATA).unwrap_or(Vec::new(&env));
        let mut filtered = Vec::new(&env);
        
        for i in 0..excuses.len() {
            let excuse = excuses.get(i).unwrap();
            if excuse.category == category {
                filtered.push_back(excuse);
            }
        }
        
        filtered
    }

    /// Remove an excuse by ID
    pub fn remove_excuse(env: Env, id: u64) {
        let mut excuses: Vec<Excuse> = env.storage().instance().get(&EXCUSE_DATA).unwrap_or(Vec::new(&env));
        
        for i in 0..excuses.len() {
            if excuses.get(i).unwrap().id == id {
                excuses.remove(i);
                env.storage().instance().set(&EXCUSE_DATA, &excuses);
                return;
            }
        }
    }
}