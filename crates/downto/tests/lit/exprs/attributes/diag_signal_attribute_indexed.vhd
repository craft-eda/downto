-- An expression after a signal attribute without a parameter whose value
-- is scalar is neither a parameter nor an index (LRM 8.6, 9.3.4, 16.2.4):
-- 'LAST_VALUE of a scalar signal, 'EVENT and 'LAST_EVENT. An index of the
-- array value of 'LAST_VALUE has the index type (LRM 8.4). NVC 1.23.1
-- rejects all four; GHDL 6.1.0 fails with an internal error;
-- signal_value_attribute_indexed.vhd is the twin.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.lv entity t.vhd
-- CHECK-NEXT: work.lv(a) architecture t.vhd
-- CHECK-NEXT:   73..79 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   73..74 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   78..79 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   117..118 s : std.standard.bit_vector
-- CHECK-NEXT:   120..121 k : std.standard.bit
-- CHECK-NEXT:   206..207 b : std.standard.bit
-- CHECK-NEXT:   211..229 s'last_value(true) : std.standard.bit attribute last_value
-- CHECK-NEXT:   211..212 s : std.standard.bit_vector
-- CHECK-NEXT:   224..228 true : error
-- CHECK-NEXT:   235..236 b : std.standard.bit
-- CHECK-NEXT:   240..255 k'last_value(0) : error
-- CHECK-NEXT:   240..252 k'last_value : error
-- CHECK-NEXT:   253..254 0 : universal_integer
-- CHECK-NEXT:   261..262 e : std.standard.boolean
-- CHECK-NEXT:   266..276 s'event(0) : error
-- CHECK-NEXT:   266..273 s'event : error
-- CHECK-NEXT:   274..275 0 : universal_integer
-- CHECK-NEXT:   282..283 t : std.standard.time
-- CHECK-NEXT:   287..302 s'last_event(0) : error
-- CHECK-NEXT:   287..299 s'last_event : error
-- CHECK-NEXT:   300..301 0 : universal_integer
-- CHECK-NEXT: t.vhd:224..228: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NEXT: t.vhd:240..252: error[DT0330]: attribute 'last_value takes no parameter, and its value of enumeration type bit cannot be indexed
-- CHECK-NEXT: t.vhd:266..273: error[DT0330]: attribute 'event takes no parameter, and its value of enumeration type boolean cannot be indexed
-- CHECK-NEXT: t.vhd:287..299: error[DT0330]: attribute 'last_event takes no parameter, and its value of physical type time cannot be indexed
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity lv is
end entity;
architecture a of lv is
  signal s : bit_vector(0 to 3);
  signal k : bit;
begin
  process (s, k)
    variable b : bit;
    variable e : boolean;
    variable t : time;
  begin
    b := s'last_value(true);
    b := k'last_value(0);
    e := s'event(0);
    t := s'last_event(0);
  end process;
end architecture;
