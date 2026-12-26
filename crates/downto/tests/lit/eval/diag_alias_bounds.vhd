-- An object alias of a scalar type with a subtype indication has the bounds and
-- the direction of its object, in a package, a process, a subprogram and a
-- generate statement alike (LRM 6.6.2).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:175..182: error[DT0419]: the subtype of this alias has the range 0 to 2147483647, but its object has the range -2147483648 to 2147483647: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:325..349: error[DT0419]: the subtype of this alias has the range 5 downto 0, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:369..376: error[DT0419]: the subtype of this alias has the range 0 to 2147483647, but its object has the range 0 to 9: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:399..403: error[DT0419]: the subtype of this alias has the range -1.7976931348623157e308 to 1.7976931348623157e308, but its object has the range 0.0 to 1.0: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:456..463: error[DT0419]: the subtype of this alias has the range -2147483648 to 2147483647, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:545..573: error[DT0419]: the subtype of this alias has the range false to false, but its object has the range false to true: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:633..641: error[DT0419]: the subtype of this alias has the range 1 to 2147483647, but its object has the range 0 to 2147483647: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant c : integer := 1;
  type arr is array (0 to 3) of natural range 0 to 9;
  type rec is record
    f : real range 0.0 to 1.0;
  end record;
  alias a1 : natural is c;
end;
use work.p.all;
entity e is
  port (q : in integer range 0 to 5; s : in arr; r : in rec);
end;
architecture x of e is
  alias a3 : integer range 5 downto 0 is q;
  alias a4 : natural is s(2);
  alias a5 : real is r.f;
begin
  g : if true generate
    alias a6 : integer is q;
  begin
  end generate;
  process
    variable v : boolean;
    alias a7 : boolean range false to false is v;
    procedure k (n : in natural) is
      alias a8 : positive is n;
    begin
    end;
  begin
    wait;
  end process;
end;
