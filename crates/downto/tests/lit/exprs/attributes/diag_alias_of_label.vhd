-- No alias denotes a label (LRM 6.6.1). NVC rejects it; GHDL 6.1.0
-- stops with an internal error.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:123..124: error[DT0333]: an alias cannot denote a label
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
begin
  lbl : process is
  begin
    wait;
  end process;
  b : block is
    alias l is lbl;
  begin
  end block;
end;
