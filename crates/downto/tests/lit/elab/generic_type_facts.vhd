-- A generic type gives no generic fact, as the facts hold the values of
-- generic constants only; the dump lists it as unknown.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: generic :top:g(0):u n 0
-- CHECK-NEXT: generic :top:g(1):u n 1
-- CHECK-NEXT: instance :top top(a)
-- CHECK-NEXT: instance :top:g(0):u cell(rtl)
-- CHECK-NEXT: instance :top:g(1):u cell(rtl)
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:g(0)
-- CHECK-NEXT: scope :top:g(0):u
-- CHECK-NEXT: scope :top:g(1)
-- CHECK-NEXT: scope :top:g(1):u
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (type t; n : natural := 1);
end entity;
architecture rtl of cell is
begin
end architecture;
entity top is
end entity;
architecture a of top is
begin
  g : for i in 0 to 1 generate
    u : entity work.cell generic map (t => bit, n => i);
  end generate;
end architecture;
