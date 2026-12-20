package prio_queue_pkg is
  generic (
    type item_t;
    function before(a, b : item_t) return boolean;
    CAPACITY : positive;
    EMPTY    : item_t
  );

  type heap_t is array (0 to CAPACITY - 1) of item_t;
  type queue_t is record
    heap  : heap_t;
    count : natural range 0 to CAPACITY;
  end record;

  constant EMPTY_QUEUE : queue_t;

  function is_full(q : queue_t) return boolean;
  function peek(q : queue_t) return item_t;
  procedure push(q : inout queue_t; item : in item_t);
  procedure pop(q : inout queue_t; item : out item_t);
end package prio_queue_pkg;

package body prio_queue_pkg is
  constant EMPTY_QUEUE : queue_t := (heap => (others => EMPTY), count => 0);

  function is_full(q : queue_t) return boolean is
  begin
    return q.count = CAPACITY;
  end function;

  function peek(q : queue_t) return item_t is
  begin
    if q.count = 0 then
      return EMPTY;
    end if;
    return q.heap(0);
  end function;

  procedure exchange(q : inout queue_t; i, j : natural) is
    variable t : item_t;
  begin
    t := q.heap(i);
    q.heap(i) := q.heap(j);
    q.heap(j) := t;
  end procedure;

  procedure push(q : inout queue_t; item : in item_t) is
    variable i : natural;
  begin
    assert not is_full(q) report "queue overflow" severity failure;
    i := q.count;
    q.heap(i) := item;
    q.count := q.count + 1;
    while i > 0 and before(q.heap(i), q.heap((i - 1) / 2)) loop
      exchange(q, i, (i - 1) / 2);
      i := (i - 1) / 2;
    end loop;
  end procedure;

  procedure pop(q : inout queue_t; item : out item_t) is
    variable i, child : natural;
  begin
    assert q.count > 0 report "queue underflow" severity failure;
    item := q.heap(0);
    q.count := q.count - 1;
    q.heap(0) := q.heap(q.count);
    q.heap(q.count) := EMPTY;
    i := 0;
    loop
      child := 2 * i + 1;
      exit when child >= q.count;
      if child + 1 < q.count and before(q.heap(child + 1), q.heap(child)) then
        child := child + 1;
      end if;
      exit when not before(q.heap(child), q.heap(i));
      exchange(q, i, child);
      i := child;
    end loop;
  end procedure;
end package body prio_queue_pkg;
