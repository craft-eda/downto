package delay_line_pkg is
  generic (
    type element_t;
    DEPTH : positive;
    IDLE  : element_t
  );

  subtype index_t is natural range 0 to DEPTH - 1;
  type line_t is array (index_t) of element_t;

  constant EMPTY : line_t := (others => IDLE);

  function push(l : line_t; e : element_t) return line_t;
  function oldest(l : line_t) return element_t;
end package delay_line_pkg;

package body delay_line_pkg is
  function push(l : line_t; e : element_t) return line_t is
    variable r : line_t;
  begin
    r(0) := e;
    for i in 1 to DEPTH - 1 loop
      r(i) := l(i - 1);
    end loop;
    return r;
  end function push;

  function oldest(l : line_t) return element_t is
  begin
    return l(DEPTH - 1);
  end function;
end package body delay_line_pkg;

package audio16 is new work.sat_arith_pkg
  generic map (WIDTH => 16, FRAC_BITS => 15, CONVERGENT => true);

package audio12 is new work.sat_arith_pkg
  generic map (WIDTH => 12, FRAC_BITS => 11, CONVERGENT => false);

package sample_delay8 is new work.delay_line_pkg
  generic map (element_t => integer, DEPTH => 8, IDLE => 0);
