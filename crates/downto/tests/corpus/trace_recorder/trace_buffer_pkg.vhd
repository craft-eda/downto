use std.textio.all;

-- Bounded trace history: keeps the most recent DEPTH entries.
package trace_buffer_pkg is
  generic (
    type entry_t;
    DEPTH : positive;
    function image(e : entry_t) return string
  );

  type entry_array is array (natural range <>) of entry_t;

  type trace_buffer is protected
    procedure push(e : entry_t);
    impure function count return natural;
    impure function dropped return natural;
    impure function get(index : natural) return entry_t;
  end protected trace_buffer;

  -- Methods of a protected type cannot take file parameters.
  procedure dump(variable trace : inout trace_buffer; file f : text; tag : string);
end package trace_buffer_pkg;

package body trace_buffer_pkg is
  type trace_buffer is protected body
    variable store : entry_array(0 to DEPTH - 1);
    variable head  : natural range 0 to DEPTH - 1 := 0;
    variable fill  : natural range 0 to DEPTH := 0;
    variable lost  : natural := 0;

    procedure push(e : entry_t) is
    begin
      store(head) := e;
      head := (head + 1) mod DEPTH;
      if fill < DEPTH then
        fill := fill + 1;
      else
        lost := lost + 1;
      end if;
    end procedure;

    impure function count return natural is
    begin
      return fill;
    end function;

    impure function dropped return natural is
    begin
      return lost;
    end function;

    impure function get(index : natural) return entry_t is
    begin
      assert index < fill report "trace index out of range" severity failure;
      return store((head + DEPTH - fill + index) mod DEPTH);
    end function;
  end protected body trace_buffer;

  procedure dump(variable trace : inout trace_buffer; file f : text; tag : string) is
    variable l : line;
  begin
    for i in 0 to trace.count - 1 loop
      write(l, tag & " " & integer'image(i) & ": " & image(trace.get(i)));
      writeline(f, l);
    end loop;
    if trace.dropped > 0 then
      write(l, tag & " dropped " & integer'image(trace.dropped));
      writeline(f, l);
    end if;
  end procedure;
end package body trace_buffer_pkg;
