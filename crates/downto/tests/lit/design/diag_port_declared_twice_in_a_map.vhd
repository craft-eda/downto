-- A second port of one name is an error (LRM 12.3). The first has the actual
-- that the port map gives it by this name, and the design is given.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK: t.vhd:35..36: error[DT0208]: e is already declared in this declarative region
-- CHECK-NOT: DT0601
-- FILE: t.vhd
entity leaf is
  port (e : in bit; e : in bit := '0');
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s : bit;
begin
  u : entity work.leaf port map (e => s);
end architecture;
