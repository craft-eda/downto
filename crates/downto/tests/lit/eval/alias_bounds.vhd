-- An object alias of a scalar type may give the subtype of its object again,
-- under another name or as a range (LRM 6.6.2).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  constant c : integer := 1;
  subtype digit is natural range 0 to 9;
  type arr is array (0 to 3) of digit;
  type rec is record
    f : real range 0.0 to 1.0;
  end record;
  alias a1 : integer is c;
  alias a3 : integer range integer'low to integer'high is c;
end;
use work.p.all;
entity e is
  port (q : in integer range 5 downto 0; s : in arr; r : in rec; b : in bit_vector(3 downto 0));
end;
architecture x of e is
  alias a4 : natural range 5 downto 0 is q;
  alias a5 : digit is s(2);
  alias a6 : integer range 0 to 9 is s(3);
  alias a7 : real range 0.0 to 1.0 is r.f;
  alias a8 : bit is b(1);
begin
  process
    procedure k (n : in natural; m : in natural range 0 to 7) is
      alias a9 : integer range 0 to integer'high is n;
      alias a10 : integer range 0 to 7 is m;
      variable v : integer range 0 to n;
      alias a11 : integer range 0 to n is v;
    begin
    end;
  begin
    wait;
  end process;
end;
