-- The bounds of an alias are compared where the value of its constant is not
-- known: with those of the subtype its declaration gives (LRM 6.6.2). In a
-- generate statement the object, of which the alias may name an element, may be
-- declared beside the alias.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:107..114: error[DT0419]: the subtype of this alias has the range -2147483648 to 2147483647, but its object has the range 0 to 2147483647: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:308..315: error[DT0419]: the subtype of this alias has the range 0 to 2147483647, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NEXT: t.vhd:379..386: error[DT0419]: the subtype of this alias has the range 0 to 2147483647, but its object has the range 0 to 7: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural);
end;
architecture a of e is
  constant c : natural := n;
  alias a1 : integer is c;
  alias a2 : natural is c;
begin
  g : if n > 0 generate
    type list is array (0 to 1) of integer range 0 to 7;
    signal v : integer range 0 to 5;
    signal w : list;
    alias a3 : natural is v;
    alias a4 : integer range 0 to 5 is v;
    alias a5 : natural is w(1);
    alias a6 : integer range 0 to 7 is w(1);
  begin
  end generate;
end;
