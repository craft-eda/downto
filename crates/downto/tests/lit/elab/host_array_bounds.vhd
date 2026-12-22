-- A host value of an array of characters has the bounds a string literal
-- of the same characters has: from the left bound of the index subtype,
-- in its direction (LRM 9.3.2, 9.3.3.3), also for a null array.
-- RUN: downto elab --top work.top -g h=10 -g e= -g s=xyz t.vhd | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic v : rv(7 downto 6) = "10" (7 downto 6)
-- CHECK-NEXT:   generic h : rv(7 downto 6) = "10" (7 downto 6)
-- CHECK-NEXT:   generic e : rv(7 downto 8) = "" (7 downto 8)
-- CHECK-NEXT:   generic s : string(1 to 3) = "xyz" (1 to 3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  subtype idx is integer range 7 downto 2;
  type rv is array (idx range <>) of bit;
end package;
use work.pk.all;
entity top is
  generic (
    v : rv := "10";
    h : rv := "10";
    e : rv := "";
    s : string := "ab");
end entity;
architecture a of top is
begin
end architecture;
