-- Relations between universal expressions: the universal relation and
-- operators convert nothing anywhere, so they win over the INTEGER ones,
-- whose literals would convert one level down (LRM 9.3.6). Both reference
-- tools accept every form.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK: (1 + 2) = (2 + 1) : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK: s'length * 2 = s'length + 8 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK: 2 ** 3 /= 4 * 2 : std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- CHECK: 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK: s'length - 1 > 0 + 0 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s : bit_vector(7 downto 0);
  constant b2 : boolean := 2 * 3 > 1 + 4;
  constant b3 : boolean := (1 + 2) = (2 + 1);
  constant b4 : boolean := s'length * 2 = s'length + 8;
  constant b5 : boolean := 2 ** 3 /= 4 * 2;
begin
  process begin
    if 2 * 3 > 1 + 4 then null; end if;
    assert s'length - 1 > 0 + 0;
    wait;
  end process;
end;
