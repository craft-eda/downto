-- An attribute name whose prefix is illegal is illegal too, and the prefix
-- has the only report, however many attributes follow it. The attributes of
-- LRM 16.2.4 need a prefix that denotes a signal: a constant is none, and
-- neither is the value of 'EVENT, 'LAST_VALUE or a user-defined attribute,
-- while 'DELAYED and 'STABLE denote signals. A range is no prefix (8.6).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   {{[0-9.]+}} k'delayed(1 ns)'delayed(1 ns) : error
-- CHECK:   {{[0-9.]+}} k'delayed(1 ns) : error
-- CHECK:   {{[0-9.]+}} k'delayed'event : error
-- CHECK-NEXT:   {{[0-9.]+}} k'delayed : error
-- CHECK:   {{[0-9.]+}} s'stable(1 ns)'event : std.standard.boolean attribute event
-- CHECK:   {{[0-9.]+}} v'delayed(1 ns)(2)'event : std.standard.boolean attribute event
-- CHECK: t.vhd:324..333: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: t.vhd:368..377: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: t.vhd:392..407: error[DT0330]: the prefix of 'delayed must denote a signal, not the value of an attribute
-- CHECK-NEXT: error[DT0330]: the prefix of 'stable must denote a signal, not the value of an attribute
-- CHECK-NEXT: error[DT0330]: the prefix of 'stable must denote a signal, not the value of an attribute
-- CHECK-NEXT: error[DT0330]: the prefix of 'event must denote a signal, not the value of an attribute
-- CHECK-NEXT: error[DT0330]: the prefix of an attribute cannot be a range (LRM 8.6, 16.2)
-- CHECK-NEXT: error[DT0315]: no visible function f accepts a string literal
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NEXT: error[DT0330]: the prefix of 'delayed must denote a signal, not a constant
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  function f(x : integer) return string is begin return "abc"; end function;
  attribute quiet : bit;
  signal s : bit;
  signal v : bit_vector(0 to 3);
  constant k : bit := '0';
  attribute quiet of s : signal is '1';
  signal n : integer;
  signal b : boolean;
begin
  b <= k'delayed(1 ns)'delayed(1 ns) = '0';
  b <= k'delayed'event;
  b <= s'event'delayed;
  b <= s'last_value'stable;
  b <= s'quiet'stable;
  b <= v'last_value(1)'event;
  b <= s'stable(1 ns)'event;
  b <= v'delayed(1 ns)(2)'event;
  n <= v'range'left;
  n <= f("ab")'length;
  n <= k'delayed'subtype'length;
  b <= k'delayed'base'left = '0';
  process is
    variable z : k'delayed'subtype;
    variable y : k'delayed'base;
  begin
    for j in k'delayed'delayed'range loop
      null;
    end loop;
    for j in k'delayed'subtype'range loop
      null;
    end loop;
    wait;
  end process;
end architecture;
