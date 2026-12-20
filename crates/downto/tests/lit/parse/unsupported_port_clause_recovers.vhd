entity e is port (a : in bit); end;
entity f is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 36..52 Entity f
-- CHECK: input.vhd:12..12: error[DT0101]: expected 'end' in design unit
