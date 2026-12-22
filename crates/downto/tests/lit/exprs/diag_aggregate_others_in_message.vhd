-- The message of a report statement or of an assertion, concurrent ones
-- included, is of type STRING and is no place of the list of LRM 9.3.3.3,
-- so an aggregate with others there, enclosed in parentheses or not, has no
-- index range (DT0319).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.rp entity t.vhd
-- CHECK-NEXT: work.rp(a) architecture t.vhd
-- CHECK-NEXT:   77..92 (others => 'a') : error
-- CHECK-NEXT:   88..91 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   105..110 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT:   118..135 ((others => 'b')) : std.standard.string
-- CHECK-NEXT:   119..134 (others => 'b') : error
-- CHECK-NEXT:   130..133 'b' : std.standard.character via std.standard.'b'
-- CHECK-NEXT:   145..149 note : std.standard.severity_level via std.standard.note
-- CHECK-NEXT:   185..190 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT:   198..217 (((others => 'c'))) : std.standard.string
-- CHECK-NEXT:   199..216 ((others => 'c')) : std.standard.string
-- CHECK-NEXT:   200..215 (others => 'c') : error
-- CHECK-NEXT:   211..214 'c' : std.standard.character via std.standard.'c'
-- CHECK-NEXT: t.vhd:77..92: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:119..134: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:200..215: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity rp is end;
architecture a of rp is
begin
  process
  begin
    report (others => 'a');
    assert false report ((others => 'b')) severity note;
    wait;
  end process;
  assert false report (((others => 'c')));
end;
