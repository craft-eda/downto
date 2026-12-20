entity event_queue is
end entity event_queue;

architecture sim of event_queue is
  type event_t;
  type event_ptr is access event_t;
  type event_t is record
    stamp     : time;
    code      : natural;
    next_node : event_ptr;
  end record;
begin
  run : process is
    variable head, node : event_ptr;
    variable total      : natural := 0;
  begin
    for i in 1 to 5 loop
      head := new event_t'(stamp => i * 10 ns, code => i, next_node => head);
    end loop;
    node := head;
    while node /= null loop
      total := total + node.code;
      node  := node.nxt;
    end loop;
    assert total = 15 severity failure;
    wait;
  end process run;
end architecture sim;
