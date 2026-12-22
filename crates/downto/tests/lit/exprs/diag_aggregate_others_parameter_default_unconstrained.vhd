-- No context of the list of LRM 9.3.3.3 names the default of a subprogram
-- parameter, and a parameter of an unconstrained array subtype gives an
-- aggregate with others no index range under any reading, enclosed in
-- parentheses or not (DT0319). The copy of the default in a subprogram body
-- that completes a declaration is reported at the declaration (LRM 4.10).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.pd package t.vhd
-- CHECK-NEXT:   47..62 (others => '0') : error
-- CHECK-NEXT:   58..61 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   98..115 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   99..114 (others => '0') : error
-- CHECK-NEXT:   110..113 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   146..161 (others => 'a') : error
-- CHECK-NEXT:   157..160 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: work.pd package body t.vhd
-- CHECK-NEXT:   233..248 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   244..247 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   301..318 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   302..317 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   313..316 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   366..381 (others => 'a') : std.standard.string
-- CHECK-NEXT:   377..380 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   416..419 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   465..480 (others => '0') : error
-- CHECK-NEXT:   476..479 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:47..62: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:99..114: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:146..161: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:465..480: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pd is
  procedure p (x : bit_vector := (others => '0'));
  procedure q (x : bit_vector := ((others => '0')));
  function f (x : string := (others => 'a')) return bit;
end;

package body pd is
  procedure p (x : bit_vector := (others => '0')) is
  begin
  end;
  procedure q (x : bit_vector := ((others => '0'))) is
  begin
  end;
  function f (x : string := (others => 'a')) return bit is
  begin
    return '0';
  end;
  procedure local (x : bit_vector := (others => '0')) is
  begin
  end;
end;
