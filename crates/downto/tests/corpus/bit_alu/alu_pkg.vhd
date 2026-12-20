library ieee;
use ieee.numeric_bit.all;

package alu_pkg is
  type alu_op_t is (
    op_add, op_sub, op_and, op_or, op_xor,
    op_sll, op_srl, op_sla, op_sra, op_rol, op_ror,
    op_slt, op_sltu
  );
  type op_class_t is (arith, logic, shift, compare, illegal);

  constant OP_BITS : positive;

  function encode(op : alu_op_t) return bit_vector;
  function decode(code : bit_vector) return alu_op_t;
  function reference(op : alu_op_t; a, b : bit_vector) return bit_vector;

  procedure check_eq generic (
    type t;
    function image(x : t) return string
  ) parameter (got, want : t; what : string);
end package alu_pkg;

package body alu_pkg is
  constant OP_BITS : positive := 4;

  function encode(op : alu_op_t) return bit_vector is
  begin
    return bit_vector(to_unsigned(alu_op_t'pos(op), OP_BITS));
  end function;

  function decode(code : bit_vector) return alu_op_t is
    constant n : natural := to_integer(unsigned(code));
  begin
    if n > alu_op_t'pos(alu_op_t'high) then
      return op_add;
    end if;
    return alu_op_t'val(n);
  end function;

  function reference(op : alu_op_t; a, b : bit_vector) return bit_vector is
    constant n : natural := to_integer(unsigned(b(b'low + 4 downto b'low)));
    variable r : bit_vector(a'length - 1 downto 0);
  begin
    case op is
      when op_add  => r := bit_vector(unsigned(a) + unsigned(b));
      when op_sub  => r := bit_vector(unsigned(a) - unsigned(b));
      when op_and  => r := a and b;
      when op_or   => r := a or b;
      when op_xor  => r := a xor b;
      when op_sll  => r := a sll n;
      when op_srl  => r := a srl n;
      when op_sla  => r := a sla n;
      when op_sra  => r := bit_vector(signed(a) sra n);
      when op_rol  => r := a rol n;
      when op_ror  => r := a ror n;
      when op_slt  =>
        r := (others => '0');
        r(0) := '1' when signed(a) < signed(b) else '0';
      when op_sltu =>
        r := (others => '0');
        r(0) := '1' when unsigned(a) < unsigned(b) else '0';
    end case;
    return r;
  end function;

  procedure check_eq generic (
    type t;
    function image(x : t) return string
  ) parameter (got, want : t; what : string) is
  begin
    assert got = want
      report what & ": got " & image(got) & ", want " & image(want)
      severity error;
  end procedure;
end package body alu_pkg;
