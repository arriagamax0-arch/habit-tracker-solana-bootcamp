use anchor_lang::prelude::*;

// IMPORTANTE: Deja el declare_id! que te generó Solana Playground por defecto.
declare_id!("11111111111111111111111111111111"); 

#[program]
pub mod habit_tracker_web3 {
    use super::*;

    // CREATE: Crea un nuevo hábito usando una PDA
    pub fn crear_habito(ctx: Context<CrearHabito>, nombre: String, meta_dias: u16) -> Result<()> {
        let habito = &mut ctx.accounts.habito;
        habito.owner = ctx.accounts.owner.key();
        habito.nombre = nombre;
        habito.racha_actual = 0;
        habito.meta_dias = meta_dias;
        habito.completado_hoy = false;

        msg!("Hábito creado exitosamente: {}", habito.nombre);
        Ok(())
    }

    // READ: Lee y muestra los datos del hábito
    pub fn ver_habito(ctx: Context<VerHabito>, nombre: String) -> Result<()> {
        let habito = &ctx.accounts.habito;
        msg!(
            "Hábito: {}, Racha: {}/{}, Completado hoy: {}", 
            habito.nombre, habito.racha_actual, habito.meta_dias, habito.completado_hoy
        );
        Ok(())
    }

    // UPDATE: Marca el hábito como completado y aumenta la racha
    pub fn actualizar_habito(ctx: Context<ActualizarHabito>, nombre: String, completado_hoy: bool) -> Result<()> {
        let habito = &mut ctx.accounts.habito;

        // Seguridad: Validamos que solo el dueño pueda modificarlo
        require!(habito.owner == ctx.accounts.owner.key(), ErrorCode::NoAutorizado);

        habito.completado_hoy = completado_hoy;
        
        if completado_hoy {
            habito.racha_actual += 1;
            msg!("¡Felicidades! Racha aumentada a: {} días", habito.racha_actual);
        } else {
            msg!("Hábito desmarcado por hoy.");
        }
        
        Ok(())
    }

    // DELETE: Cierra la cuenta y devuelve la renta (SOL) al owner
    pub fn eliminar_habito(_ctx: Context<EliminarHabito>, nombre: String) -> Result<()> {
        msg!("Hábito eliminado de la blockchain.");
        Ok(())
    }
}

// --- CONTEXTOS ---

#[derive(Accounts)]
#[instruction(nombre: String)] // Pasamos el nombre como semilla para permitir múltiples hábitos
pub struct CrearHabito<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Habito::INIT_SPACE,
        seeds = [b"habito", owner.key().as_ref(), nombre.as_bytes()],
        bump
    )]
    pub habito: Account<'info, Habito>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct VerHabito<'info> {
    #[account(
        seeds = [b"habito", owner.key().as_ref(), nombre.as_bytes()],
        bump
    )]
    pub habito: Account<'info, Habito>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct ActualizarHabito<'info> {
    #[account(
        mut,
        seeds = [b"habito", owner.key().as_ref(), nombre.as_bytes()],
        bump
    )]
    pub habito: Account<'info, Habito>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct EliminarHabito<'info> {
    #[account(
        mut,
        close = owner, // Cierra la cuenta y regresa el SOL
        seeds = [b"habito", owner.key().as_ref(), nombre.as_bytes()],
        bump
    )]
    pub habito: Account<'info, Habito>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

// --- ESTRUCTURA DE DATOS ---

#[account]
#[derive(InitSpace)]
pub struct Habito {
    pub owner: Pubkey,
    #[max_len(30)]
    pub nombre: String,
    pub racha_actual: u16,
    pub meta_dias: u16,
    pub completado_hoy: bool,
}

// --- MANEJO DE ERRORES ---

#[error_code]
pub enum ErrorCode {
    #[msg("No eres el propietario de este hábito y no puedes modificarlo.")]
    NoAutorizado,
}
