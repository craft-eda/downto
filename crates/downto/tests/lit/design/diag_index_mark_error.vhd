-- An index that is a type mark with an error leaves no subtype for what
-- SUBTYPE denotes: it is unknown because of that error, and the rest of the
-- design is there (DS-12, LRM 8.4, 16.2.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of signal by_name: error, DT0101 at t.vhd:{{[0-9.]+}}: expected a subtype indication
-- CHECK: signal by_name : unknown 0, unresolved at
-- CHECK-NEXT: signal after_it : type
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  subtype index is 3 range 0 to 3;
  constant m : words(0 to 5) := (others => "00");
  signal by_name : m(index)'subtype;
  signal after_it : bit;
begin
end architecture;
