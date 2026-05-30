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
}

#[derive(BorshSerialize, BorshDeserialize)]
enum InstructionData {
    Increase(u32),
    Decrease(u32),
    Init,
}

entrypoint!(process_instruction);

pub fn process_instruction(
    _pubkey: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let mut iter = _accounts.iter();
    let counter_account = next_account_info(&mut iter)?;
    let user_account = next_account_info(&mut iter)?;

    if !user_account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if counter_account.owner != _pubkey {
        return Err(ProgramError::IncorrectProgramId);
    }

    let mut counter = Counter::try_from_slice(&counter_account.data.borrow())?;

    let instruction_data = InstructionData::try_from_slice(instruction_data)
        .map_err(|_e| ProgramError::InvalidInstructionData)?;

    match instruction_data {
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
        InstructionData::Increase(x) => {
            if counter.authority != *user_account.key {
                return Err(ProgramError::IllegalOwner);
            }
            if !counter.is_initialized {
                return Err(ProgramError::UninitializedAccount);
            }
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
