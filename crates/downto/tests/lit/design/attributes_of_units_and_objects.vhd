-- The attributes of the entity, the architecture, a generic, a port and each
-- class of object, with the subtype that the attribute or its value gives
-- (DS-5, LRM 6.7, 7.2, 14.4.3.2). A value of a constrained array subtype has the
-- index range of that.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.attrs.tag of entity : type 5 = "the entity" (1 to 10) at
-- CHECK-NEXT: attribute work.attrs.loc of constant g : type 6 = (x => 3, y => 0) at
-- CHECK-NEXT: attribute work.attrs.code of port p : type 8 = "0101" (3 downto 0) at
-- CHECK-NEXT: attribute work.attrs.tag of architecture : type 9 = "rtl" (1 to 3) at
-- CHECK-NEXT: attribute work.attrs.loc of signal s : type 6 = (x => 4, y => 7) at
-- CHECK-NEXT: attribute work.attrs.tag of constant c : type 10 = "7" (1 to 1) at
-- CHECK-NEXT: attribute work.attrs.tag of file f : type 11 = "" (1 to 0) at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
package attrs is
  subtype nibble is bit_vector(3 downto 0);
  type place is record x, y : integer; end record;
  attribute code : nibble;
  attribute loc : place;
  attribute tag : string;
end package;
use work.attrs.all;
entity top is
  generic (g : integer := 3);
  port (p : in bit);
  attribute tag of top : entity is "the entity";
  attribute loc of g : constant is (g, 0);
  attribute code of p : signal is b"0101";
end entity;
architecture rtl of top is
  attribute tag of rtl : architecture is "rtl";
  signal s : bit;
  constant c : integer := 7;
  type numbers is file of integer;
  file f : numbers;
  attribute loc of s : signal is (y => c, x => g + 1);
  attribute tag of c : constant is integer'image(c);
  attribute tag of f : file is "";
begin
end architecture;
