-- A name of an alias of a type declared by an incomplete type declaration
-- denotes that type (LRM 6.6.1), so before the end of its full declaration
-- it may only be the type mark of the designated subtype of an access type
-- (LRM 5.4.2): `al'pos` there is DT0306, `access al` is not, and `al'pos`
-- after the full declaration names the complete type. The alias
-- declaration itself is the deviation DT0910, reported under --strict.
-- NVC 1.23.1 and GHDL 6.1.0 both reject the first `al'pos`.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:90..92: error[DT0306]: type a is incomplete here, named through alias al: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type a;
  alias al is a;
  type ra is access al;
  constant k : integer := al'pos('1');
  type a is ('0', '1');
  constant j : integer := al'pos('1');
end;
