-- Calls of a protected type's method in every kind of complete context:
-- the method takes part in overload resolution like any function, and its
-- result types the context around it (LRM 8.3, 12.5). That an unknown
-- operand defers its whole context is tested on every context by
-- an_unknown_operand_defers_its_whole_context.

-- CASE: w6 protected method calls as operands, actuals, ranges, targets and case selectors
-- TOOLS: accept
-- RUN: w6 i=42 b=true g=2 i=1 k=0 k=1 v=42 two
-- ROW: 42 => std.standard.integer (from universal_integer)
-- ROW: "i=" & integer'image(i) @1 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "b=" & boolean'image(b) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "i=" & integer'image(i) @2 => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "v=" & integer'image(v(2)) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: v(2) => std.standard.integer index
-- ROW: c.get + 1 => std.standard.integer via work.plus6."+"
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: c.get = c.get => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: "g=" & integer'image(c.get) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(c.get) => std.standard.string attribute image
-- ROW: f(c.get) => std.standard.integer via work.plus6.f[1]
-- ROW: c.get - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: "k=" & integer'image(k) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: k => std.standard.integer
-- ROW: v(c.get) => std.standard.integer index
-- ROW: 1 + 2 => std.standard.integer via work.plus6."+"
-- ROW: c.get @8 => std.standard.integer via work.plus6.counter.get
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
package plus6 is
  function "+" (l, r : integer) return integer;
  function f (x : integer) return integer;
  function f (x : real) return integer;
  type counter is protected
    impure function get return integer;
  end protected;
end package;
package body plus6 is
  function "+" (l, r : integer) return integer is begin return 42; end;
  function f (x : integer) return integer is begin return 1; end;
  function f (x : real) return integer is begin return 2; end;
  type counter is protected body
    impure function get return integer is begin return 2; end;
  end protected body;
end package body;
use work.plus6.all;
entity w6 is end;
architecture t of w6 is
  shared variable c : counter;
  type arr is array (0 to 3) of integer;
begin
  process
    variable i : integer;
    variable b : boolean;
    variable v : arr;
  begin
    i := c.get + 1;
    report "i=" & integer'image(i);
    b := c.get = c.get;
    report "b=" & boolean'image(b);
    report "g=" & integer'image(c.get);
    i := f(c.get);
    report "i=" & integer'image(i);
    for k in 0 to c.get - 1 loop
      report "k=" & integer'image(k);
    end loop;
    v(c.get) := 1 + 2;
    report "v=" & integer'image(v(2));
    case c.get is
      when 2 => report "two";
      when others => report "other";
    end case;
    wait;
  end process;
end;
