-- Every subprogram declaration needs a body in the same declarative region
-- (for a package, its body; for a protected type, its protected body), a
-- deferred constant a full declaration in the package body and a protected
-- type a protected body (LRM 4.3, 4.8, 5.6.3). Overloads are paired by
-- their parameter and result type marks.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:24..25: error[DT0220]: deferred constant k has no full declaration
-- CHECK-NEXT: e.vhd:115..116: error[DT0220]: function f has no body
-- CHECK-NEXT: e.vhd:158..159: error[DT0220]: procedure g has no body
-- CHECK-NEXT: e.vhd:236..239: error[DT0220]: function get has no body
-- CHECK-NEXT: e.vhd:653..658: error[DT0220]: procedure local has no body
-- CHECK-NEXT: e.vhd:680..682: error[DT0220]: protected type lt has no body
-- CHECK-NEXT: e.vhd:774..779: error[DT0220]: function inner has no body
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : natural;
  constant ok : natural;
  function f(x : natural) return natural;
  function f(x : boolean) return natural;
  procedure g;
  type pt is protected
    procedure put(v : natural);
    impure function get return natural;
  end protected;
end package;
package body p is
  constant ok : natural := 1;
  function f(x : natural) return natural is
  begin
    return x;
  end function;
  type pt is protected body
    variable n : natural := 0;
    procedure put(v : natural) is
    begin
      n := v;
    end procedure;
  end protected body;
end package body;
entity mc is
end entity;
architecture a of mc is
  procedure local(x : natural);
  type lt is protected
    procedure put(v : natural);
  end protected;
begin
  process
    function inner return natural;
  begin
    wait;
  end process;
end architecture;
