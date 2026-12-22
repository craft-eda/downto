-- The twin of the parenthesised aggregate targets: aggregate targets and
-- names as actuals are accepted (LRM 10.5.2.1, 10.6.2.1, 4.2.2.1).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.tg entity t.vhd
-- CHECK-NEXT: work.tg(a) architecture t.vhd
-- CHECK-NEXT:   90..96 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   90..91 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   95..96 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   143..149 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   143..144 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   148..149 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   161..162 v : std.standard.bit_vector
-- CHECK-NEXT:   166..170 "10" : std.standard.bit_vector
-- CHECK-NEXT:   219..225 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   219..220 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   224..225 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   237..238 v : std.standard.bit_vector
-- CHECK-NEXT:   242..246 "10" : std.standard.bit_vector
-- CHECK-NEXT:   325..331 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   325..326 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   330..331 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   346..354 (v1, v2) : std.standard.bit_vector
-- CHECK-NEXT:   347..349 v1 : std.standard.bit
-- CHECK-NEXT:   351..353 v2 : std.standard.bit
-- CHECK-NEXT:   358..375 bit_vector'("10") : std.standard.bit_vector qualified
-- CHECK-NEXT:   369..375 ("10") : std.standard.bit_vector
-- CHECK-NEXT:   370..374 "10" : std.standard.bit_vector
-- CHECK-NEXT:   381..389 (s1, s2) : std.standard.bit_vector
-- CHECK-NEXT:   382..384 s1 : std.standard.bit
-- CHECK-NEXT:   386..388 s2 : std.standard.bit
-- CHECK-NEXT:   393..410 bit_vector'("10") : std.standard.bit_vector qualified
-- CHECK-NEXT:   404..410 ("10") : std.standard.bit_vector
-- CHECK-NEXT:   405..409 "10" : std.standard.bit_vector
-- CHECK-NEXT:   416..422 pv(vv) : procedure via work.tg(a).pv
-- CHECK-NEXT:   419..421 vv : std.standard.bit_vector
-- CHECK-NEXT:   428..434 ps(sv) : procedure via work.tg(a).ps
-- CHECK-NEXT:   431..433 sv : std.standard.bit_vector
-- CHECK-NEXT:   463..471 (s1, s2) : std.standard.bit_vector
-- CHECK-NEXT:   464..466 s1 : std.standard.bit
-- CHECK-NEXT:   468..470 s2 : std.standard.bit
-- CHECK-NEXT:   475..492 bit_vector'("01") : std.standard.bit_vector qualified
-- CHECK-NEXT:   486..492 ("01") : std.standard.bit_vector
-- CHECK-NEXT:   487..491 "01" : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity tg is end;
architecture a of tg is
  signal s1, s2 : bit;
  signal sv : bit_vector(0 to 1);
  procedure pv (variable v : out bit_vector(0 to 1)) is begin v := "10"; end;
  procedure ps (signal v : out bit_vector(0 to 1)) is begin v <= "10"; end;
begin
  process
    variable v1, v2 : bit;
    variable vv : bit_vector(0 to 1);
  begin
    (v1, v2) := bit_vector'("10");
    (s1, s2) <= bit_vector'("10");
    pv(vv);
    ps(sv);
    wait;
  end process;
  (s1, s2) <= bit_vector'("01");
end;
