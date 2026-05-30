use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
struct Counter {
    is_initialized: bool,
    count: u32,
    authority: Pubkey,
} // 37 bytes

#[derive(BorshSerialize, BorshDeserialize)]
enum InstructionData {
    Increase(u32),
    Decrease(u32),
    Init,
}

entrypoint!(process_instruction);

pub fn process_instruction(
    _pubkey: &Pubkey, // public key of program 
    _accounts: &[AccountInfo], // accounts of counter and user who is modifying
    instruction_data: &[u8], // instructions in binary
) -> ProgramResult {
    let mut iter = _accounts.iter();
    let counter_account = next_account_info(&mut iter)?;
    let user_account = next_account_info(&mut iter)?;

    // check if the user has actually signed transaction on chain
    if !user_account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    } 

    // check if the account is actually the program's
    if counter_account.owner != _pubkey {
        return Err(ProgramError::IncorrectProgramId);
    }

    // fetch counter from instructions using borshdeserialization
    let mut counter = Counter::try_from_slice(&counter_account.data.borrow())?;

    // fetch instructions using borshdeserialization
    let instruction_data = InstructionData::try_from_slice(instruction_data)
        .map_err(|_e| ProgramError::InvalidInstructionData)?;

    match instruction_data {
        // initializing (can only be done once)
        InstructionData::Init => {
            if !counter_account.is_signer {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if counter.is_initialized {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            let init_counter = Counter {
                is_initialized: true,
                count: 0,
                authority: *user_account.key,
            };
            init_counter.serialize(&mut *counter_account.data.borrow_mut())?;
        }
        // operations (can only performed by the user who initialized it)
        InstructionData::Increase(x) => {
            if counter.authority != *user_account.key {
                return Err(ProgramError::IllegalOwner);
            }
            if !counter.is_initialized {
                return Err(ProgramError::UninitializedAccount);
            }
            // check if count's value does not go out of u32 bound,
            // then add/subtract
            counter.count = counter
                .count
                .checked_add(x)
                .ok_or(ProgramError::InvalidArgument)?;
            counter.serialize(&mut *counter_account.data.borrow_mut())?;
        }
        InstructionData::Decrease(x) => {
            if counter.authority != *user_account.key {
                return Err(ProgramError::IllegalOwner);
            }
            if !counter.is_initialized {
                return Err(ProgramError::UninitializedAccount);
            }
            counter.count = counter
                .count
                .checked_sub(x)
                .ok_or(ProgramError::InvalidArgument)?;
            counter.serialize(&mut *counter_account.data.borrow_mut())?;
        }
    }

    Ok(())
}
