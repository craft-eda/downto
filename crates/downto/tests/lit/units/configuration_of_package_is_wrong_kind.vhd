-- A configuration configures an entity.
-- RUN: not downto units p.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration of work.p
-- CHECK: error[DT0204]: work.p is a package, expected an entity
-- FILE: p.vhd
package p is
end;
configuration c of p is
  for a
  end for;
end;
