-- Generate statements in the concurrent body: for, if and case.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label g for-generate
-- CHECK-NEXT: 1 label h if-generate
-- CHECK-NEXT: 2 label k case-generate
-- CHECK-NEXT: 3 signal s : (subtype bit)
-- CHECK-NEXT: 4 signal t : (subtype bit)
-- CHECK-NEXT: 5 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: for-generate g
-- CHECK-NEXT: 0 parameter i in (to 0 3)
-- CHECK-NEXT: alternative
-- CHECK-NEXT: alternative
-- CHECK-NEXT: alternative
-- CHECK-NEXT: alternative
-- CHECK-NEXT: alternative
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: g: for-generate parameter i in (to 0 3)
-- CHECK-NEXT: signal-assign (apply v i) <= [s]
-- CHECK-NEXT: h: if-generate
-- CHECK-NEXT: when (= s '1')
-- CHECK-NEXT: signal-assign t <= ['1']
-- CHECK-NEXT: when (= s '0')
-- CHECK-NEXT: signal-assign t <= ['0']
-- CHECK-NEXT: else
-- CHECK-NEXT: k: case-generate v
-- CHECK-NEXT: when "0000"
-- CHECK-NEXT: signal-assign t <= ['1']
-- CHECK-NEXT: when others
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  g : for i in 0 to 3 generate
    v(i) <= s;
  end generate;
  h : if s = '1' generate
    t <= '1';
  elsif s = '0' generate
    t <= '0';
  else generate
  end generate;
  k : case v generate
    when "0000" => t <= '1';
    when others =>
  end generate;
end architecture;
