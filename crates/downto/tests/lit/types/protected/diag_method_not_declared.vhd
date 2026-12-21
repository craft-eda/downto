-- Only the subprograms a protected type declaration declares are methods
-- that can be selected from an object of the type: a name it does not
-- declare, a subprogram only its body declares and a variable of its body
-- are not (LRM 5.6.2, 5.6.3, 8.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:608..615: error[DT0385]: protected type counter has no method reset: only the subprograms its declaration declares can be selected from an object of it (LRM 8.3)
-- CHECK-NEXT: t.vhd:621..629: error[DT0385]: protected type counter has no method helper: only the subprograms its declaration declares can be selected from an object of it (LRM 8.3)
-- CHECK-NEXT: t.vhd:640..643: error[DT0385]: protected type counter has no method v: only the subprograms its declaration declares can be selected from an object of it (LRM 8.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type counter is protected
    procedure add (n : integer);
    impure function get return integer;
  end protected;
end;
package body p is
  type counter is protected body
    variable v : integer := 0;
    procedure add (n : integer) is
    begin
      v := v + n;
    end;
    impure function get return integer is
    begin
      return v;
    end;
    procedure helper is
    begin
    end;
  end protected body;
end;
use work.p.all;
entity e is
end;
architecture a of e is
  shared variable c : counter;
begin
  process
    variable n : integer;
  begin
    c.add(1);
    n := c.get;
    c.reset;
    c.helper;
    n := c.v;
    wait;
  end process;
end;
