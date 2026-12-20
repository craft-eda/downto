-- A table-driven RV32I assembler used to build decoder stimulus. It is
-- written independently of the decoder: encodings come from a table of
-- opcode and function fields.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library rv_lib;
use rv_lib.rv_types_pkg.all;

package rv_asm_pkg is
  type encoding_t is record
    opcode : std_ulogic_vector(6 downto 0);
    funct3 : std_ulogic_vector(2 downto 0);
    funct7 : std_ulogic_vector(6 downto 0);
  end record encoding_t;

  type encoding_array is array (legal_op_t) of encoding_t;

  constant F7_ZERO : std_ulogic_vector(6 downto 0) := "0000000";
  constant F7_ALT  : std_ulogic_vector(6 downto 0) := "0100000";

  constant ENC : encoding_array := (
    op_lui    => ("0110111", "000", F7_ZERO),
    op_auipc  => ("0010111", "000", F7_ZERO),
    op_jal    => ("1101111", "000", F7_ZERO),
    op_jalr   => ("1100111", "000", F7_ZERO),
    op_beq    => ("1100011", "000", F7_ZERO),
    op_bne    => ("1100011", "001", F7_ZERO),
    op_blt    => ("1100011", "100", F7_ZERO),
    op_bge    => ("1100011", "101", F7_ZERO),
    op_bltu   => ("1100011", "110", F7_ZERO),
    op_bgeu   => ("1100011", "111", F7_ZERO),
    op_lb     => ("0000011", "000", F7_ZERO),
    op_lh     => ("0000011", "001", F7_ZERO),
    op_lw     => ("0000011", "010", F7_ZERO),
    op_lbu    => ("0000011", "100", F7_ZERO),
    op_lhu    => ("0000011", "101", F7_ZERO),
    op_sb     => ("0100011", "000", F7_ZERO),
    op_sh     => ("0100011", "001", F7_ZERO),
    op_sw     => ("0100011", "010", F7_ZERO),
    op_addi   => ("0010011", "000", F7_ZERO),
    op_slti   => ("0010011", "010", F7_ZERO),
    op_sltiu  => ("0010011", "011", F7_ZERO),
    op_xori   => ("0010011", "100", F7_ZERO),
    op_ori    => ("0010011", "110", F7_ZERO),
    op_andi   => ("0010011", "111", F7_ZERO),
    op_slli   => ("0010011", "001", F7_ZERO),
    op_srli   => ("0010011", "101", F7_ZERO),
    op_srai   => ("0010011", "101", F7_ALT),
    op_add    => ("0110011", "000", F7_ZERO),
    op_sub    => ("0110011", "000", F7_ALT),
    op_sll    => ("0110011", "001", F7_ZERO),
    op_slt    => ("0110011", "010", F7_ZERO),
    op_sltu   => ("0110011", "011", F7_ZERO),
    op_xor    => ("0110011", "100", F7_ZERO),
    op_srl    => ("0110011", "101", F7_ZERO),
    op_sra    => ("0110011", "101", F7_ALT),
    op_or     => ("0110011", "110", F7_ZERO),
    op_and    => ("0110011", "111", F7_ZERO),
    op_fence  => ("0001111", "000", F7_ZERO),
    op_ecall  => ("1110011", "000", F7_ZERO),
    op_ebreak => ("1110011", "000", F7_ZERO));

  -- Clamp an arbitrary integer into the immediate range of an operation.
  function legal_imm(op : legal_op_t; raw : integer) return integer;

  function assemble(op  : legal_op_t;
                    rd  : reg_index_t := 0;
                    rs1 : reg_index_t := 0;
                    rs2 : reg_index_t := 0;
                    imm : integer     := 0) return instr_word_t;
end package rv_asm_pkg;

package body rv_asm_pkg is
  function reg(r : reg_index_t) return std_ulogic_vector is
  begin
    return std_ulogic_vector(to_unsigned(r, 5));
  end function reg;

  function legal_imm(op : legal_op_t; raw : integer) return integer is
    constant fmt : format_t := OP_INFO(op).format;
  begin
    if is_shift_imm(op) then
      return raw mod 32;
    end if;
    case fmt is
      when fmt_i | fmt_s => return (raw mod 4096) - 2048;
      when fmt_b         => return ((raw mod 4096) - 2048) * 2;
      when fmt_u         => return ((raw mod 1024) - 512) * 4096;
      when fmt_j         => return ((raw mod 2 ** 20) - 2 ** 19) * 2;
      when others        => return 0;
    end case;
  end function legal_imm;

  function assemble(op  : legal_op_t;
                    rd  : reg_index_t := 0;
                    rs1 : reg_index_t := 0;
                    rs2 : reg_index_t := 0;
                    imm : integer     := 0) return instr_word_t is
    constant e : encoding_t := ENC(op);
    constant v : std_ulogic_vector(31 downto 0) := std_ulogic_vector(to_signed(imm, 32));
  begin
    case op is
      when op_ecall  => return x"00000073";
      when op_ebreak => return x"00100073";
      when op_fence  => return x"0000000F";
      when op_slli | op_srli | op_srai =>
        return e.funct7 & v(4 downto 0) & reg(rs1) & e.funct3 & reg(rd) & e.opcode;
      when others => null;
    end case;
    case OP_INFO(op).format is
      when fmt_r =>
        return e.funct7 & reg(rs2) & reg(rs1) & e.funct3 & reg(rd) & e.opcode;
      when fmt_i =>
        return v(11 downto 0) & reg(rs1) & e.funct3 & reg(rd) & e.opcode;
      when fmt_s =>
        return v(11 downto 5) & reg(rs2) & reg(rs1) & e.funct3 & v(4 downto 0) & e.opcode;
      when fmt_b =>
        return v(12) & v(10 downto 5) & reg(rs2) & reg(rs1) & e.funct3
               & v(4 downto 1) & v(11) & e.opcode;
      when fmt_u =>
        return v(31 downto 12) & reg(rd) & e.opcode;
      when fmt_j =>
        return v(20) & v(10 downto 1) & v(11) & v(19 downto 12) & reg(rd) & e.opcode;
      when fmt_none =>
        return (others => '0');
    end case;
  end function assemble;
end package body rv_asm_pkg;
