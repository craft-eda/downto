entity req_queue_tb is
end entity req_queue_tb;

architecture sim of req_queue_tb is
  type request;
  type request_ptr is access request;
  type request is record
    id   : natural;
    next_req : request_ptr;
  end record;
begin
  drive : process is
    constant NONE : request_ptr := null;
    variable head, node : request_ptr;
    variable served : natural := 0;
  begin
    head := NONE;
    for i in 1 to 4 loop
      node := new request'(id => i, next_req => head);
      head := node;
    end loop;
    while head /= null loop
      node := head;
      head := head.next_req;
      served := served + 1;
      deallocate(node);
    end loop;
    assert served = 4 report "lost requests" severity failure;
    wait;
  end process drive;
end architecture sim;
