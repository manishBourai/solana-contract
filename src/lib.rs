use borsh::{BorshDeserialize,BorshSerialize};

#[cfg(not(feature = "no-entrypoint"))]
pub mod entrypoint {
    use std::collections::btree_map::VacantEntry;

    use borsh::{BorshDeserialize, BorshSchema, BorshSerialize};
    use solana_program::{
        account_info::{AccountInfo,next_account_info},
        msg,
        entrypoint,
        entrypoint::ProgramResult,
        pubkey::Pubkey,
    };

    entrypoint!(process_instruction);

    #[derive(BorshDeserialize,BorshSerialize,Debug,Clone)]
    struct Counter{
        count:u8,
    }

    #[derive(BorshDeserialize,BorshSchema,Debug,Clone, Copy)]
    enum Instruction{
        Increase(u8),
        Decrease(u8)
    }

    pub fn process_instruction(
        program_id: &Pubkey,
        accounts: &[AccountInfo],
        instruction_data: &[u8],
    ) -> ProgramResult {

        let acc = next_account_info(&mut accounts.iter())?;
        msg!("a");
        let instruction_type:Instruction=Instruction::try_from_slice(instruction_data)?;
        let mut count_data= Counter::try_from_slice(&acc.data.borrow())?;
        match instruction_type {
            Instruction::Increase(value)=>{
                count_data.count+=value;
            },
            Instruction::Decrease(value)=>{
                count_data.count-=value;
            }
        }

        count_data.serialize(&mut *acc.data.borrow_mut())?;
        msg!("done");
        
        // Decode and dispatch instructions here.
        // todo!()
        Ok(())
    }
}

// Additional code goes here.