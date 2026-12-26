-- Two instances of one label are an error (LRM 12.3), and an external name
-- finds the object of the first one, whatever the second one declares.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: b: work.one(a)
-- CHECK-NEXT: constant k : integer = 5
-- CHECK-NEXT: b: work.two(a)
-- CHECK-NEXT: after_both: block
-- CHECK-NEXT: constant c : integer = 5
-- CHECK-NEXT: external constant .top.b.k : integer -> :top:b:k
-- CHECK-NEXT: error[DT0216]: b is already declared in this declarative region
-- FILE: t.vhd
entity one is
end entity;
architecture a of one is
  constant k : integer := 5;
begin
end architecture;
entity two is
end entity;
architecture a of two is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  b : entity work.one;
  b : entity work.two;
  after_both : block
    constant c : integer := << constant .top.b.k : integer >>;
  begin
  end block;
end architecture;
