library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package isa_pkg is
  constant XLEN  : positive := 16;
  constant NREGS : positive := 8;

  subtype word is std_ulogic_vector(XLEN - 1 downto 0);
  subtype reg_index is natural range 0 to NREGS - 1;
  subtype immediate is integer range -2048 to 2047;

  type opcode is (OP_ALU, OP_ADDI, OP_LUI, OP_LW, OP_SW, OP_BEQ, OP_BNE, OP_JMP, OP_HALT);
  type alu_func is (F_ADD, F_SUB, F_AND, F_OR, F_XOR, F_SLL, F_SRL, F_SLT);

  type instruction is record
    op   : opcode;
    func : alu_func;
    rd   : reg_index;
    rs1  : reg_index;
    rs2  : reg_index;
    imm  : immediate;
  end record instruction;

  constant BUBBLE : instruction := (op => OP_ADDI, func => F_ADD, rd => 0, rs1 => 0, rs2 => 0, imm => 0);

  type program is array (natural range <>) of word;

  function clog2(n : positive) return natural;
  function encode(i : instruction) return word;
  function decode(w : word) return instruction;
  function writes_rd(i : instruction) return boolean;
  function reads_rs2(i : instruction) return boolean;

  function alu(f : alu_func; rd, rs1, rs2 : reg_index) return word;
  function addi(rd, rs1 : reg_index; imm : integer) return word;
  function lui(rd : reg_index; imm : natural) return word;
  function lw(rd, base : reg_index; offset : integer) return word;
  function sw(base, src : reg_index; offset : integer) return word;
  function beq(rs1, rs2 : reg_index; offset : integer) return word;
  function bne(rs1, rs2 : reg_index; offset : integer) return word;
  function jmp(offset : integer) return word;
  function halt return word;
end package isa_pkg;

package body isa_pkg is
  constant OPCODE_BITS : natural := 4;
  constant REG_BITS    : natural := 3;

  function clog2(n : positive) return natural is
    variable bits  : natural := 0;
    variable reach : positive := 1;
  begin
    while reach < n loop
      reach := reach * 2;
      bits  := bits + 1;
    end loop;
    return bits;
  end function clog2;

  function reg_field(r : reg_index) return std_ulogic_vector is
  begin
    return std_ulogic_vector(to_unsigned(r, REG_BITS));
  end function;

  function reg_at(w : word; hi : natural) return reg_index is
  begin
    return to_integer(unsigned(w(hi downto hi - REG_BITS + 1)));
  end function;

  function encode(i : instruction) return word is
    variable w : word := (others => '0');
  begin
    w(15 downto 12) := std_ulogic_vector(to_unsigned(opcode'pos(i.op), OPCODE_BITS));
    case i.op is
      when OP_ALU =>
        w(11 downto 9) := reg_field(i.rd);
        w(8 downto 6)  := reg_field(i.rs1);
        w(5 downto 3)  := reg_field(i.rs2);
        w(2 downto 0)  := std_ulogic_vector(to_unsigned(alu_func'pos(i.func), 3));
      when OP_ADDI | OP_LW =>
        w(11 downto 9) := reg_field(i.rd);
        w(8 downto 6)  := reg_field(i.rs1);
        w(5 downto 0)  := std_ulogic_vector(to_signed(i.imm, 6));
      when OP_SW | OP_BEQ | OP_BNE =>
        w(11 downto 9) := reg_field(i.rs1);
        w(8 downto 6)  := reg_field(i.rs2);
        w(5 downto 0)  := std_ulogic_vector(to_signed(i.imm, 6));
      when OP_LUI =>
        w(11 downto 9) := reg_field(i.rd);
        w(8 downto 0)  := std_ulogic_vector(to_unsigned(i.imm, 9));
      when OP_JMP =>
        w(11 downto 0) := std_ulogic_vector(to_signed(i.imm, 12));
      when OP_HALT =>
        null;
    end case;
    return w;
  end function encode;

  function decode(w : word) return instruction is
    constant code : natural := to_integer(unsigned(w(15 downto 12)));
    variable i    : instruction := BUBBLE;
  begin
    if code > opcode'pos(opcode'high) then
      i.op := OP_HALT;
      return i;
    end if;
    i.op := opcode'val(code);
    case i.op is
      when OP_ALU =>
        i.rd   := reg_at(w, 11);
        i.rs1  := reg_at(w, 8);
        i.rs2  := reg_at(w, 5);
        i.func := alu_func'val(to_integer(unsigned(w(2 downto 0))));
      when OP_ADDI | OP_LW =>
        i.rd  := reg_at(w, 11);
        i.rs1 := reg_at(w, 8);
        i.imm := to_integer(signed(w(5 downto 0)));
      when OP_SW | OP_BEQ | OP_BNE =>
        i.rs1 := reg_at(w, 11);
        i.rs2 := reg_at(w, 8);
        i.imm := to_integer(signed(w(5 downto 0)));
      when OP_LUI =>
        i.rd  := reg_at(w, 11);
        i.imm := to_integer(unsigned(w(8 downto 0)));
      when OP_JMP =>
        i.imm := to_integer(signed(w(11 downto 0)));
      when OP_HALT =>
        null;
    end case;
    return i;
  end function decode;

  function writes_rd(i : instruction) return boolean is
  begin
    return i.rd /= 0 and (i.op = OP_ALU or i.op = OP_ADDI or i.op = OP_LUI or i.op = OP_LW);
  end function;

  function reads_rs2(i : instruction) return boolean is
  begin
    case i.op is
      when OP_ALU | OP_SW | OP_BEQ | OP_BNE => return true;
      when others => return false;
    end case;
  end function;

  function alu(f : alu_func; rd, rs1, rs2 : reg_index) return word is
  begin
    return encode((op => OP_ALU, func => f, rd => rd, rs1 => rs1, rs2 => rs2, imm => 0));
  end function;

  function addi(rd, rs1 : reg_index; imm : integer) return word is
  begin
    return encode((OP_ADDI, F_ADD, rd, rs1, 0, imm));
  end function;

  function lui(rd : reg_index; imm : natural) return word is
  begin
    return encode((OP_LUI, F_ADD, rd, 0, 0, imm));
  end function;

  function lw(rd, base : reg_index; offset : integer) return word is
  begin
    return encode((OP_LW, F_ADD, rd, base, 0, offset));
  end function;

  function sw(base, src : reg_index; offset : integer) return word is
  begin
    return encode((op => OP_SW, func => F_ADD, rd => 0, rs1 => base, rs2 => src, imm => offset));
  end function;

  function beq(rs1, rs2 : reg_index; offset : integer) return word is
  begin
    return encode((op => OP_BEQ, func => F_SUB, rd => 0, rs1 => rs1, rs2 => rs2, imm => offset));
  end function;

  function bne(rs1, rs2 : reg_index; offset : integer) return word is
  begin
    return encode((op => OP_BNE, func => F_SUB, rd => 0, rs1 => rs1, rs2 => rs2, imm => offset));
  end function;

  function jmp(offset : integer) return word is
  begin
    return encode((op => OP_JMP, func => F_ADD, imm => offset, others => 0));
  end function;

  function halt return word is
  begin
    return encode((OP_HALT, F_ADD, 0, 0, 0, 0));
  end function;
end package body isa_pkg;
