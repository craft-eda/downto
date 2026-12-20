-- Extended \top\ and basic top are different names.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: work.\top\ entity
-- CHECK-NEXT: work.top missing
-- CHECK-NEXT: arch a
-- CHECK: error[DT0202]: no design unit work.top
-- FILE: e.vhd
entity \top\ is
end;
architecture a of top is
begin
end;
