library ieee;
use ieee.std_logic_1164.all;

package isa_pkg is
  type op_class_t is (op_alu, op_alu_imm, op_load, op_store, op_branch, op_jal, op_lui, op_system, op_illegal);
  type alu_fn_t is (fn_add, fn_sub, fn_sll, fn_slt, fn_xor, fn_srl, fn_sra, fn_or, fn_and);

  type ctrl_t is record
    class     : op_class_t;
    alu_fn    : alu_fn_t;
    reg_write : std_ulogic;
    mem_read  : std_ulogic;
    mem_write : std_ulogic;
    uses_imm  : std_ulogic;
  end record;

  constant NOP_CTRL : ctrl_t := (op_illegal, fn_add, '0', '0', '0', '0');

  function classify(opcode : std_ulogic_vector(6 downto 0)) return op_class_t;
  function alu_function(funct3 : std_ulogic_vector(2 downto 0); funct7_5 : std_ulogic; is_imm : boolean) return alu_fn_t;
  function sign_extend(v : std_ulogic_vector; width : positive) return std_ulogic_vector;
  function is_compressed(low_bits : bit_vector(1 downto 0)) return boolean;
end package isa_pkg;

package body isa_pkg is
  function classify(opcode : std_ulogic_vector(6 downto 0)) return op_class_t is
  begin
    case? opcode is
      when "0110011" => return op_alu;
      when "0010011" => return op_alu_imm;
      when "0000011" => return op_load;
      when "0100011" => return op_store;
      when "1100011" => return op_branch;
      when "110-111" => return op_jal;
      when "0-10111" => return op_lui;
      when "1110011" => return op_system;
      when others    => return op_illegal;
    end case?;
  end function;

  function alu_function(funct3 : std_ulogic_vector(2 downto 0); funct7_5 : std_ulogic; is_imm : boolean) return alu_fn_t is
    variable key : std_ulogic_vector(3 downto 0);
  begin
    key := funct7_5 & funct3;
    if is_imm and (funct3 ?/= "-01") = '1' then
      key(3) := '0';
    end if;
    case? key is
      when "0000" => return fn_add;
      when "1000" => return fn_sub;
      when "-001" => return fn_sll;
      when "-01-" => return fn_slt;
      when "-100" => return fn_xor;
      when "0101" => return fn_srl;
      when "1101" => return fn_sra;
      when "-110" => return fn_or;
      when "-111" => return fn_and;
      when others => return fn_add;
    end case?;
  end function;

  function sign_extend(v : std_ulogic_vector; width : positive) return std_ulogic_vector is
    alias src : std_ulogic_vector(v'length - 1 downto 0) is v;
    variable result : std_ulogic_vector(width - 1 downto 0) := (others => src(src'high));
  begin
    result(src'range) := src;
    return result;
  end function;

  function is_compressed(low_bits : bit_vector(1 downto 0)) return boolean is
  begin
    return (low_bits ?/= "11") = '1';
  end function;
end package body isa_pkg;
