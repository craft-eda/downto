-- The element subtype of the base type of an array type is the base type
-- of a composite element subtype, and so again at every depth (LRM
-- 5.3.2.1): an unbounded array type, so no prefix of 'LENGTH (LRM 16.2.3).
-- A subtype declared by such a chain of attributes denotes the same
-- subtype as the chain written in place, and its 'LENGTH is reported
-- alike (x, x3, x4 and the chains written in place).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  subtype lw is bit_vector(3 downto 0);
  type la is array (natural range <>) of lw;
  type l2 is array (natural range <>) of la(0 to 1);
  type ca is array (0 to 1) of la(0 to 1);
  subtype x is la'base'element;
  subtype x3 is l2'base'element'element;
  subtype x4 is ca'base'element'element;
  constant k1 : integer := x'length;
  constant k2 : integer := x3'length;
  constant k3 : integer := x4'length;
  constant k4 : integer := la'base'element'length;
  constant k5 : integer := l2'base'element'element'length;
end package;
