-- The value of a generic, from its actual or from its default when it is
-- unassociated or open, must belong to the subtype of the formal after
-- implicit subtype conversion (LRM 6.5.6.2, 14.3.3.1, 14.3.3.2); the
-- subtype may name earlier generics (14.3.2). DT0400 marks a value outside
-- a range, DT0401 an array of the wrong length, each at the actual or
-- default with the instance path. The ok_ instances are the clean twins.
-- Kept one bad_ instance at a time, NVC 1.23.1 and GHDL 6.1.0 reject each,
-- and both accept the file without them.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic big : natural = 9
-- CHECK-NEXT:   ok_n: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 7
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:   bad_n: work.leaf(a)
-- CHECK-NEXT:     generic n : ?
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:   ok_mask: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "1010" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:   bad_mask: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : ?
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:   ok_init: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     generic init : bit_vector(2 downto 0) = "101" (2 downto 0)
-- CHECK-NEXT:   bad_init: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     generic init : ?
-- CHECK-NEXT:   ok_default: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:   bad_default: work.leaf(a)
-- CHECK-NEXT:     generic n : integer range 0 to 7 = 0
-- CHECK-NEXT:     generic mask : bit_vector(3 downto 0) = "0000" (3 downto 0)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     generic init : ?
-- CHECK-NEXT: t.vhd:177..183: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_default)
-- CHECK-NEXT: t.vhd:432..435: error[DT0400]: value 9 is outside the range 0 to 7 of integer (in instance :top:bad_n)
-- CHECK-NEXT: t.vhd:546..551: error[DT0401]: value of length 3 does not match the length 4 of bit_vector (in instance :top:bad_mask)
-- CHECK-NEXT: t.vhd:679..684: error[DT0401]: value of length 3 does not match the length 2 of bit_vector (in instance :top:bad_init)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (
    n    : natural range 0 to 7 := 0;
    mask : bit_vector(3 downto 0) := "0000";
    w    : positive := 4;
    init : bit_vector(w - 1 downto 0) := "0000");
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
  generic (big : natural := 9);
end entity;
architecture rtl of top is
begin
  ok_n : entity work.leaf generic map (n => 7);
  bad_n : entity work.leaf generic map (n => big);
  ok_mask : entity work.leaf generic map (mask => x"A");
  bad_mask : entity work.leaf generic map (mask => "101");
  ok_init : entity work.leaf generic map (w => 3, init => "101");
  bad_init : entity work.leaf generic map (w => 2, init => "101");
  ok_default : entity work.leaf generic map (w => 4, init => open);
  bad_default : entity work.leaf generic map (w => 3);
end architecture;
