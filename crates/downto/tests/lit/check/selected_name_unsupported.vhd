package p is
  constant n : integer := 3;
  constant z : integer := p.n;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: error[DT0101]: expected ';' after declaration
