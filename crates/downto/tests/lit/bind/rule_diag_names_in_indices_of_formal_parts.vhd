-- The index expressions of a formal designator resolve at the
-- association, in every prefix of the formal part (LRM 6.5.7.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK:   397..400 one -> work.p.one@constant
-- CHECK-NEXT:   402..405 one -> work.p.one@constant
-- CHECK:   418..421 one -> work.p.one@constant
-- CHECK-NEXT:   423..426 two -> work.p.two@constant
-- CHECK:   439..442 two -> work.p.two@constant
-- CHECK:   485..488 one -> work.p.one@constant
-- CHECK:   514..517 two -> work.p.two@constant
-- CHECK:   530..533 two -> work.p.two@constant
-- CHECK: t.vhd:490..495: error[DT0206]: three is not declared
-- CHECK-NEXT: t.vhd:508..512: error[DT0206]: four is not declared
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant one : integer := 1;
  constant two : integer := 2;
  type pair is array (1 to 2) of bit_vector(1 to 2);
end package;
use work.p.all;
entity sub is
  port (i : in pair);
end entity;
architecture a of sub is
begin
end architecture;
use work.p.all;
entity top is end entity;
architecture a of top is
  signal s, t : bit_vector(1 to 2);
begin
  x : entity work.sub port map (i(one)(one) => s(1), i(one)(two) => s(2), i(two) => t);
  y : entity work.sub port map (i(one)(three) => s(1), i(four)(two) => s(2), i(two) => t);
end architecture;
