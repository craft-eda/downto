-- A message may be an aggregate with others as the operand of a qualified
-- expression of a fully constrained subtype (LRM 9.3.3.3 i), or an
-- aggregate without others (LRM 10.3, 10.4).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.rp entity t.vhd
-- CHECK-NEXT: work.rp(a) architecture t.vhd
-- CHECK-NEXT:   65..71 1 to 3 : std.standard.integer range
-- CHECK-NEXT:   65..66 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   70..71 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   109..127 s3'(others => 'a') : std.standard.string qualified
-- CHECK-NEXT:   112..127 (others => 'a') : std.standard.string
-- CHECK-NEXT:   123..126 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   140..145 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT:   153..173 s3'((others => 'b')) : std.standard.string qualified
-- CHECK-NEXT:   156..173 ((others => 'b')) : std.standard.string
-- CHECK-NEXT:   157..172 (others => 'b') : std.standard.string
-- CHECK-NEXT:   168..171 'b' : std.standard.character via std.standard.'b'
-- CHECK-NEXT:   183..187 note : std.standard.severity_level via std.standard.note
-- CHECK-NEXT:   223..228 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT:   236..259 ("c" & (1 to 2 => 'c')) : std.standard.string
-- CHECK-NEXT:   237..258 "c" & (1 to 2 => 'c') : std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- CHECK-NEXT:   237..240 "c" : std.standard.string
-- CHECK-NEXT:   243..258 (1 to 2 => 'c') : std.standard.string
-- CHECK-NEXT:   244..250 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   244..245 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   249..250 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   254..257 'c' : std.standard.character via std.standard.'c'
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity rp is end;
architecture a of rp is
  subtype s3 is string(1 to 3);
begin
  process
  begin
    report s3'(others => 'a');
    assert false report s3'((others => 'b')) severity note;
    wait;
  end process;
  assert false report ("c" & (1 to 2 => 'c'));
end;
