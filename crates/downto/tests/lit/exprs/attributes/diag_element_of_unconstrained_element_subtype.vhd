-- 'ELEMENT of an array subtype denotes its element subtype as the
-- subtype's constraints leave it (LRM 16.2.3): one whose index ranges no
-- constraint defines is no prefix of 'LENGTH (LRM 16.2.3), whether it is
-- written as a chain of attributes or declared as a subtype, by one
-- attribute or by a chain of them (n1, n2, n3). A subtype that constrains
-- its elements but leaves its own index ranges open is partially
-- constrained (x5, cw; LRM 5.1).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not a partially constrained subtype of array type u2
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type u2
-- CHECK-NEXT: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not a partially constrained subtype of array type cw
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type la is array (natural range <>) of bit_vector;
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  subtype s2 is la'element;
  subtype x2 is u3(0 to 0)(0 to 0);
  subtype x5 is u2(open)(3 downto 0);
  constant k1 : integer := s2'length;
  constant k2 : integer := x2'element'element'length;
  constant k3 : integer := u3'element'element'length;
  constant k4 : integer := x5'length;
  subtype n1 is u3'element'element;
  subtype n2 is x2'element'element;
  subtype n3 is x2'base'element;
  constant k5 : integer := n1'length;
  constant k6 : integer := n2'length;
  constant k7 : integer := n3'length;
  type cw is array (natural range <>) of bit_vector(0 to 3);
  constant k8 : integer := cw'length;
end package;
