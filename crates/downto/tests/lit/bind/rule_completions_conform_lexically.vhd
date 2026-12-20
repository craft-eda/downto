-- A subprogram body and the full declaration of a deferred constant must
-- lexically conform to their declarations (LRM 4.10): case, layout, the
-- word pure, numeric literals of equal value and an expanded name for a
-- simple name may differ; a mode, a class, an identifier list or a type
-- mark may not.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:343..344: error[DT0221]: the subtype of constant k does not conform to its deferred declaration
-- CHECK-NEXT: e.vhd:24..25: note: declared here
-- CHECK-NEXT: e.vhd:507..508: error[DT0221]: the body of g does not conform to its declaration
-- CHECK-NEXT: e.vhd:134..135: note: declared here
-- CHECK-NEXT: e.vhd:571..572: error[DT0221]: the body of h does not conform to its declaration
-- CHECK-NEXT: e.vhd:169..170: note: declared here
-- CHECK-NEXT: e.vhd:809..810: error[DT0221]: the body of c does not conform to its declaration
-- CHECK-NEXT: e.vhd:285..286: note: declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : natural;
  constant m : natural;
  function f(x : natural; y : natural := 16) return natural;
  procedure g(signal s : out bit);
  procedure h(a, b : natural);
  function pf return natural;
  function e(x : std.standard.natural) return natural;
  procedure c(x : natural);
end package;
package body p is
  constant k : integer := 1;
  constant m : NATURAL := 2;
  function f(X : Natural; y : natural := 16#10#) return natural is
  begin
    return x;
  end function;
  procedure g(signal s : inout bit) is
  begin
  end procedure;
  procedure h(a : natural; b : natural) is
  begin
  end procedure;
  pure function pf return natural is
  begin
    return 0;
  end function;
  function e(x : natural) return std.standard.natural is
  begin
    return x;
  end function;
  procedure c(constant x : natural) is
  begin
  end procedure;
end package body;
