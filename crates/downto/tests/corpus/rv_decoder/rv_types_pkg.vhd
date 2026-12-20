-- Operation, format and control-signal types of an RV32I decoder, with a
-- constant table that gives the control fields of every operation.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package rv_types_pkg is
  subtype instr_word_t is std_ulogic_vector(31 downto 0);
  subtype reg_index_t is natural range 0 to 31;

  type rv_op_t is (
    op_lui, op_auipc, op_jal, op_jalr,
    op_beq, op_bne, op_blt, op_bge, op_bltu, op_bgeu,
    op_lb, op_lh, op_lw, op_lbu, op_lhu,
    op_sb, op_sh, op_sw,
    op_addi, op_slti, op_sltiu, op_xori, op_ori, op_andi, op_slli, op_srli, op_srai,
    op_add, op_sub, op_sll, op_slt, op_sltu, op_xor, op_srl, op_sra, op_or, op_and,
    op_fence, op_ecall, op_ebreak, op_illegal);

  subtype legal_op_t is rv_op_t range op_lui to op_ebreak;
  subtype branch_op_t is rv_op_t range op_beq to op_bgeu;
  subtype load_op_t is rv_op_t range op_lb to op_lhu;
  subtype store_op_t is rv_op_t range op_sb to op_sw;

  type format_t is (fmt_r, fmt_i, fmt_s, fmt_b, fmt_u, fmt_j, fmt_none);
  type unit_t is (unit_alu, unit_load, unit_store, unit_branch, unit_jump, unit_system,
                  unit_illegal);
  type alu_op_t is (alu_add, alu_sub, alu_sll, alu_slt, alu_sltu, alu_xor, alu_srl,
                    alu_sra, alu_or, alu_and, alu_pass_b);
  type cmp_t is (cmp_none, cmp_eq, cmp_ne, cmp_lt, cmp_ge, cmp_ltu, cmp_geu);

  type op_info_t is record
    format    : format_t;
    unit      : unit_t;
    alu       : alu_op_t;
    cmp       : cmp_t;
    mem_bytes : natural range 0 to 4;
    mem_zext  : boolean;
    imm_src   : boolean;
    writes_rd : boolean;
  end record op_info_t;

  type op_info_array is array (rv_op_t range <>) of op_info_t;

  constant ALU_R  : op_info_t := (fmt_r, unit_alu, alu_add, cmp_none, 0, false, false, true);
  constant ALU_I  : op_info_t := (fmt_i, unit_alu, alu_add, cmp_none, 0, false, true, true);
  constant BRANCH : op_info_t := (fmt_b, unit_branch, alu_sub, cmp_eq, 0, false, false, false);
  constant LOAD   : op_info_t := (fmt_i, unit_load, alu_add, cmp_none, 4, false, true, true);
  constant STORE  : op_info_t := (fmt_s, unit_store, alu_add, cmp_none, 4, false, true, false);
  constant SYS    : op_info_t := (fmt_none, unit_system, alu_add, cmp_none, 0, false, false, false);

  -- Variants of the templates above differ only in a field or two.
  constant OP_INFO : op_info_array(rv_op_t) := (
    op_lui     => (fmt_u, unit_alu, alu_pass_b, cmp_none, 0, false, true, true),
    op_auipc   => (fmt_u, unit_alu, alu_add, cmp_none, 0, false, true, true),
    op_jal     => (fmt_j, unit_jump, alu_add, cmp_none, 0, false, true, true),
    op_jalr    => (fmt_i, unit_jump, alu_add, cmp_none, 0, false, true, true),
    op_beq     => BRANCH,
    op_bne     => (fmt_b, unit_branch, alu_sub, cmp_ne, 0, false, false, false),
    op_blt     => (format => fmt_b, unit => unit_branch, alu => alu_slt, cmp => cmp_lt,
                   mem_bytes => 0, mem_zext => false, imm_src => false, writes_rd => false),
    op_bge     => (format => fmt_b, unit => unit_branch, alu => alu_slt, cmp => cmp_ge,
                   mem_bytes => 0, others => false),
    op_bltu    => (format => fmt_b, unit => unit_branch, alu => alu_sltu, cmp => cmp_ltu,
                   mem_bytes => 0, others => false),
    op_bgeu    => (format => fmt_b, unit => unit_branch, alu => alu_sltu, cmp => cmp_geu,
                   mem_bytes => 0, others => false),
    op_lb      => (fmt_i, unit_load, alu_add, cmp_none, 1, false, true, true),
    op_lh      => (fmt_i, unit_load, alu_add, cmp_none, 2, false, true, true),
    op_lw      => LOAD,
    op_lbu     => (fmt_i, unit_load, alu_add, cmp_none, 1, true, true, true),
    op_lhu     => (fmt_i, unit_load, alu_add, cmp_none, 2, true, true, true),
    op_sb      => (fmt_s, unit_store, alu_add, cmp_none, 1, false, true, false),
    op_sh      => (fmt_s, unit_store, alu_add, cmp_none, 2, false, true, false),
    op_sw      => STORE,
    op_addi    => ALU_I,
    op_slti    => (fmt_i, unit_alu, alu_slt, cmp_none, 0, false, true, true),
    op_sltiu   => (fmt_i, unit_alu, alu_sltu, cmp_none, 0, false, true, true),
    op_xori    => (fmt_i, unit_alu, alu_xor, cmp_none, 0, false, true, true),
    op_ori     => (fmt_i, unit_alu, alu_or, cmp_none, 0, false, true, true),
    op_andi    => (fmt_i, unit_alu, alu_and, cmp_none, 0, false, true, true),
    op_slli    => (fmt_i, unit_alu, alu_sll, cmp_none, 0, false, true, true),
    op_srli    => (fmt_i, unit_alu, alu_srl, cmp_none, 0, false, true, true),
    op_srai    => (fmt_i, unit_alu, alu_sra, cmp_none, 0, false, true, true),
    op_add     => ALU_R,
    op_sub     => (fmt_r, unit_alu, alu_sub, cmp_none, 0, false, false, true),
    op_sll     => (fmt_r, unit_alu, alu_sll, cmp_none, 0, false, false, true),
    op_slt     => (fmt_r, unit_alu, alu_slt, cmp_none, 0, false, false, true),
    op_sltu    => (fmt_r, unit_alu, alu_sltu, cmp_none, 0, false, false, true),
    op_xor     => (fmt_r, unit_alu, alu_xor, cmp_none, 0, false, false, true),
    op_srl     => (fmt_r, unit_alu, alu_srl, cmp_none, 0, false, false, true),
    op_sra     => (fmt_r, unit_alu, alu_sra, cmp_none, 0, false, false, true),
    op_or      => (fmt_r, unit_alu, alu_or, cmp_none, 0, false, false, true),
    op_and     => (fmt_r, unit_alu, alu_and, cmp_none, 0, false, false, true),
    op_fence | op_ecall | op_ebreak => SYS,
    op_illegal => (fmt_none, unit_illegal, alu_add, cmp_none, 0, false, false, false));

  type decoded_t is record
    op        : rv_op_t;
    info      : op_info_t;
    rd        : reg_index_t;
    rs1       : reg_index_t;
    rs2       : reg_index_t;
    imm       : signed(31 downto 0);
    uses_rs1  : boolean;
    uses_rs2  : boolean;
  end record decoded_t;

  constant NOP_DECODED : decoded_t := (
    op => op_addi, info => ALU_I, rd => 0, rs1 => 0, rs2 => 0,
    imm => (others => '0'), uses_rs1 => true, uses_rs2 => false);

  function uses_rs1(f : format_t) return boolean;
  function uses_rs2(f : format_t) return boolean;
  function is_shift_imm(op : rv_op_t) return boolean;
end package rv_types_pkg;

package body rv_types_pkg is
  function uses_rs1(f : format_t) return boolean is
  begin
    return f = fmt_r or f = fmt_i or f = fmt_s or f = fmt_b;
  end function uses_rs1;

  function uses_rs2(f : format_t) return boolean is
  begin
    return f = fmt_r or f = fmt_s or f = fmt_b;
  end function uses_rs2;

  function is_shift_imm(op : rv_op_t) return boolean is
  begin
    return op = op_slli or op = op_srli or op = op_srai;
  end function is_shift_imm;
end package body rv_types_pkg;
