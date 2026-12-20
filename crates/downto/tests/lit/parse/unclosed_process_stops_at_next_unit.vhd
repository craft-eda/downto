architecture a of e is
begin
  process begin
    wait;
end;
entity next_one is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..59 Architecture a of e
-- CHECK-NEXT: 60..83 Entity next_one
-- CHECK-NEXT: input.vhd:54..54: error[DT0101]: expected 'end process'
-- CHECK-NOT: error
