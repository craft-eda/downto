-- The declarations of an instance are elaborated with its generics (LRM
-- 14.4.1, 14.4.2): the entity's, then the architecture's (11.7.3). A
-- constant's value, a range and a signal's initial value that depend on a
-- generic must belong to their subtypes in each instance (14.4.2.5, 5.2.1,
-- 5.3.2.2); static evaluation leaves them to elaboration. DT0400 and DT0401
-- mark them, with the instance path; ok_leaf is the clean twin.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   ok_leaf: work.leaf(a)
-- CHECK-NEXT:     generic w : natural = 4
-- CHECK-NEXT:     generic start : integer = 3
-- CHECK-NEXT:     constant ent_last : natural = 3
-- CHECK-NEXT:     constant mask : bit_vector(3 downto 0) = "1111" (3 downto 0)
-- CHECK-NEXT:     signal cnt : idx_t
-- CHECK-NEXT:     signal reg : bit_vector(3 downto 0)
-- CHECK-NEXT:     constant table : bit_vector(0 to 3) = "1111" (0 to 3)
-- CHECK-NEXT:   bad_start: work.leaf(a)
-- CHECK-NEXT:     generic w : natural = 4
-- CHECK-NEXT:     generic start : integer = 4
-- CHECK-NEXT:     constant ent_last : natural = 3
-- CHECK-NEXT:     constant mask : bit_vector(3 downto 0) = "1111" (3 downto 0)
-- CHECK-NEXT:     signal cnt : idx_t
-- CHECK-NEXT:     signal reg : bit_vector(3 downto 0)
-- CHECK-NEXT:     constant table : bit_vector(0 to 3) = "1111" (0 to 3)
-- CHECK-NEXT:   bad_mask: work.leaf(a)
-- CHECK-NEXT:     generic w : natural = 3
-- CHECK-NEXT:     generic start : integer = 0
-- CHECK-NEXT:     constant ent_last : natural = 2
-- CHECK-NEXT:     constant mask : ?
-- CHECK-NEXT:     signal cnt : idx_t
-- CHECK-NEXT:     signal reg : bit_vector(2 downto 0)
-- CHECK-NEXT:     constant table : bit_vector(0 to 3) = "1111" (0 to 3)
-- CHECK-NEXT:   bad_last: work.leaf(a)
-- CHECK-NEXT:     generic w : natural = 0
-- CHECK-NEXT:     generic start : integer = 0
-- CHECK-NEXT:     constant ent_last : ?
-- CHECK-NEXT:     constant mask : ?
-- CHECK-NEXT:     signal cnt : ?
-- CHECK-NEXT:     signal reg : bit_vector(-1 downto 0)
-- CHECK-NEXT:     constant table : bit_vector(0 to 3) = "1111" (0 to 3)
-- CHECK-NEXT: t.vhd:100..105: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural (in instance :top:bad_last)
-- CHECK-NEXT: t.vhd:241..247: error[DT0401]: value of length 4 does not match the length 0 of bit_vector (in instance :top:bad_last)
-- CHECK-NEXT: t.vhd:241..247: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_mask)
-- CHECK-NEXT: t.vhd:273..278: error[DT0400]: value 4 is outside the range 0 to 3 of idx_t (in instance :top:bad_start)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : natural := 4; start : integer := 0);
  constant ent_last : natural := w - 1;
end entity;
architecture a of leaf is
  subtype idx_t is natural range 0 to ent_last;
  constant mask : bit_vector(w - 1 downto 0) := "1111";
  signal cnt : idx_t := start;
  signal reg : bit_vector(w - 1 downto 0) := mask;
  constant table : bit_vector(0 to 3) := (others => '1');
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  ok_leaf : entity work.leaf generic map (w => 4, start => 3);
  bad_start : entity work.leaf generic map (w => 4, start => 4);
  bad_mask : entity work.leaf generic map (w => 3, start => 0);
  bad_last : entity work.leaf generic map (w => 0, start => 0);
end architecture;
