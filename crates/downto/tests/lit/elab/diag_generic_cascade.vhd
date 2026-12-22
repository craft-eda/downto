-- A recursive design entity whose generic leaves its subtype stops where
-- the value fails (LRM 14.3.3.2, DT0400): nothing beneath that instance
-- is elaborated, and the depth limit is never reached.
-- RUN: not downto elab --top work.rec t.vhd 2>&1 | FileCheck %s
-- CHECK: rec: work.rec(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   u: work.rec(a)
-- CHECK-NEXT:     generic n : natural = 2
-- CHECK-NEXT:     signal s : bit_vector(2 downto 0)
-- CHECK-NEXT:     u: work.rec(a)
-- CHECK-NEXT:       generic n : natural = 1
-- CHECK-NEXT:       signal s : bit_vector(1 downto 0)
-- CHECK-NEXT:       u: work.rec(a)
-- CHECK-NEXT:         generic n : natural = 0
-- CHECK-NEXT:         signal s : bit_vector(0 downto 0)
-- CHECK-NEXT:         u: work.rec(a)
-- CHECK-NEXT:           generic n : ?
-- CHECK-NEXT:           signal s : ?
-- CHECK-NEXT:           statements: not elaborated, a generic has no value
-- CHECK-NEXT: t.vhd:164..169: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural (in instance :rec:u:u:u:u)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity rec is
  generic (n : natural := 3);
end entity;
architecture a of rec is
  signal s : bit_vector(n downto 0);
begin
  u : entity work.rec generic map (n => n - 1);
end architecture;
