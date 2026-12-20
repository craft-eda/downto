-- Instruction set of a small accumulator machine: one accumulator, a word
-- addressed data memory and a 16-bit instruction word holding a 4-bit
-- opcode and an 8-bit operand.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package accum_isa_pkg is
  type opcode_t is (op_nop, op_lda, op_ldi, op_sta, op_add, op_sub, op_and, op_or,
                    op_xor, op_shl, op_shr, op_jmp, op_jz, op_jn, op_out, op_halt);

  constant DATA_BITS    : positive := 16;
  constant ADDR_BITS    : positive := 8;
  constant OPERAND_MAX  : natural  := 2 ** ADDR_BITS - 1;

  subtype word_t is std_ulogic_vector(DATA_BITS - 1 downto 0);
  subtype operand_t is natural range 0 to OPERAND_MAX;

  type instr_t is record
    op      : opcode_t;
    operand : operand_t;
  end record instr_t;

  type program_t is array (natural range <>) of instr_t;
  type word_array is array (natural range <>) of word_t;

  constant NOP_INSTR : instr_t := (op => op_nop, operand => 0);
  constant ZERO_WORD : word_t  := (others => '0');

  function encode(i : instr_t) return word_t;
  function decode(w : word_t) return instr_t;
  function mnemonic(op : opcode_t) return string;
  function to_string(i : instr_t) return string;
  function uses_memory(op : opcode_t) return boolean;
  function rom_read(prog : program_t; addr : natural) return word_t;

  -- Assembler helpers: one function per mnemonic.
  function nop return instr_t;
  function ldi(value : operand_t) return instr_t;
  function lda(addr : operand_t) return instr_t;
  function sta(addr : operand_t) return instr_t;
  function add(addr : operand_t) return instr_t;
  function sub(addr : operand_t) return instr_t;
  function and_m(addr : operand_t) return instr_t;
  function or_m(addr : operand_t) return instr_t;
  function xor_m(addr : operand_t) return instr_t;
  function shl return instr_t;
  function shr return instr_t;
  function jmp(target : operand_t) return instr_t;
  function jz(target : operand_t) return instr_t;
  function jn(target : operand_t) return instr_t;
  function output return instr_t;
  function halt return instr_t;
end package accum_isa_pkg;

package body accum_isa_pkg is
  function encode(i : instr_t) return word_t is
    variable w : word_t := ZERO_WORD;
  begin
    w(15 downto 12) := std_ulogic_vector(to_unsigned(opcode_t'pos(i.op), 4));
    w(ADDR_BITS - 1 downto 0) := std_ulogic_vector(to_unsigned(i.operand, ADDR_BITS));
    return w;
  end function encode;

  function decode(w : word_t) return instr_t is
    variable code : natural;
  begin
    code := to_integer(unsigned(w(15 downto 12)));
    return (op      => opcode_t'val(code),
            operand => to_integer(unsigned(w(ADDR_BITS - 1 downto 0))));
  end function decode;

  function mnemonic(op : opcode_t) return string is
    constant full : string := opcode_t'image(op);
  begin
    -- Drop the "op_" prefix of the enumeration literal.
    return full(full'left + 3 to full'right);
  end function mnemonic;

  function to_string(i : instr_t) return string is
  begin
    case i.op is
      when op_nop | op_shl | op_shr | op_out | op_halt =>
        return mnemonic(i.op);
      when others =>
        return mnemonic(i.op) & " " & integer'image(i.operand);
    end case;
  end function to_string;

  function uses_memory(op : opcode_t) return boolean is
  begin
    case op is
      when op_lda | op_sta | op_add | op_sub | op_and | op_or | op_xor => return true;
      when others => return false;
    end case;
  end function uses_memory;

  function rom_read(prog : program_t; addr : natural) return word_t is
  begin
    if addr >= prog'low and addr <= prog'high then
      return encode(prog(addr));
    end if;
    return encode(NOP_INSTR);
  end function rom_read;

  function make(op : opcode_t; operand : operand_t := 0) return instr_t is
  begin
    return (op, operand);
  end function make;

  function nop return instr_t is begin return make(op_nop); end function;
  function ldi(value : operand_t) return instr_t is begin return make(op_ldi, value); end function;
  function lda(addr : operand_t) return instr_t is begin return make(op_lda, addr); end function;
  function sta(addr : operand_t) return instr_t is begin return make(op_sta, addr); end function;
  function add(addr : operand_t) return instr_t is begin return make(op_add, addr); end function;
  function sub(addr : operand_t) return instr_t is begin return make(op_sub, addr); end function;
  function and_m(addr : operand_t) return instr_t is begin return make(op_and, addr); end function;
  function or_m(addr : operand_t) return instr_t is begin return make(op_or, addr); end function;
  function xor_m(addr : operand_t) return instr_t is begin return make(op_xor, addr); end function;
  function shl return instr_t is begin return make(op_shl); end function;
  function shr return instr_t is begin return make(op_shr); end function;
  function jmp(target : operand_t) return instr_t is begin return make(op_jmp, target); end function;
  function jz(target : operand_t) return instr_t is begin return make(op_jz, target); end function;
  function jn(target : operand_t) return instr_t is begin return make(op_jn, target); end function;
  function output return instr_t is begin return make(op_out); end function;
  function halt return instr_t is begin return make(op_halt); end function;
end package body accum_isa_pkg;
