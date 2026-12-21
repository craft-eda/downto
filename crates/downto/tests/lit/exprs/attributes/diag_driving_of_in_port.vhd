-- 'DRIVING of a port needs mode out, inout or buffer (LRM 16.2.4); both
-- reference tools reject an in port.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 78..79 d : std.standard.bit
-- CHECK-NEXT: 122..123 b : std.standard.boolean
-- CHECK-NEXT: 127..136 d'driving : error
-- CHECK-NEXT: t.vhd:127..136: error[DT0330]: attribute 'driving needs a signal of mode out, inout or buffer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit);
end;
architecture a of e is
begin
  process (d) is
    variable b : boolean;
  begin
    b := d'driving;
  end process;
end;
