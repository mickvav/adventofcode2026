module ranges
    use iso_fortran_env, only: int64
    implicit none
    private
    public range, iminus, plus, condopgt, condoplt,&
            rfilter, rangeset_plus, rangeset_iminus,&
            rangeset_cond, rangeset_full_size, rangeset_full_count, unite_enabled

    type, public :: range
        integer(int64) :: vmin,vmax,count       
    end type
    integer :: unite_enabled = 1

contains

    function rangeset_full_count(r)
            type(range),allocatable,intent(in) :: r(:)
            integer(int64) :: rangeset_full_count
            integer :: i
            rangeset_full_count = 0
            do i=1,size(r)
                rangeset_full_count = rangeset_full_count + r(i)%count
            end do
    end function
                

    function rangeset_full_size(r)
            ! assumption - filter already ran !!!
            type(range),allocatable,intent(in) :: r(:)
            integer(int64) :: rangeset_full_size
            integer :: i
            rangeset_full_size = 0
            do i=1,size(r)
                rangeset_full_size = rangeset_full_size + r(i)%vmax - r(i)%vmin + 1
            end do
    end function

    function rfilter(r)
            type(range),allocatable,intent(in) :: r(:)
            type(range),allocatable :: rfilter(:)
            integer(int64) :: vmin,vmax
            integer :: i,j,used, adding
            character, allocatable :: buff(:)
            allocate(rfilter(size(r)))
            vmin = r(1)%vmin
            vmax = r(1)%vmax
            do i=1,size(r)
                    vmin = min(vmin, r(i)%vmin)
                    vmax = max(vmax, r(i)%vmax)
            end do
            allocate(buff(vmax-vmin +1))
            do i=1,vmax-vmin+1
                    buff(i) = '0'
            end do
            do i=1,size(r)
                    do j=r(i)%vmin, r(i)%vmax
                        buff(j-vmin + 1) = '1'
                    end do
            end do
            used = 1
            rfilter(1)%vmin = vmin
            rfilter(1)%vmax = vmax
            adding = 1
            do i=1,vmax-vmin+1
                 if (buff(i) == '1') then
                         if (adding == 1) then
                                 rfilter(used)%vmax= vmin + i - 1
                         else
                                 adding = 1
                                 used = used + 1
                                 rfilter(used)%vmin = vmin + i - 1
                                 rfilter(used)%vmax = vmin + i - 1
                         end if
                 else
                         adding = 0
                 end if
            end do
            rfilter = reshape(rfilter, (/used/))
    end function



    function rangeset_plus(rs, dv) 
            type(range),allocatable,intent(in) :: rs(:)
            integer(int64),intent(in) :: dv
            integer :: i
            type(range),allocatable :: rangeset_plus(:)
            allocate(rangeset_plus(size(rs)))
            do i=1,size(rs)
                rangeset_plus(i) = plus(rs(i), dv)
            end do
    end function

    function rangeset_iminus(rs, dv) 
            type(range),allocatable,intent(in) :: rs(:)
            integer(int64),intent(in) :: dv
            integer :: i
            type(range),allocatable :: rangeset_iminus(:)
            allocate(rangeset_iminus(size(rs)))
            do i=1,size(rs)
                rangeset_iminus(i) = iminus(rs(i), dv)
            end do
    end function



    function plus(r, dv)
            type(range),intent(in) :: r
            integer(int64),intent(in) :: dv
            type(range) :: plus
            plus%vmin = r%vmin + dv
            plus%vmax = r%vmax + dv
            plus%count = r%count
    end function
    function iminus(r, dv)
            type(range),intent(in) :: r
            integer(int64),intent(in) :: dv
            type(range) :: iminus
            iminus%vmin = dv - r%vmax
            iminus%vmax = dv - r%vmin
            iminus%count = r%count
    end function
    
    function rangeset_cond(rs, dv, op, op1, threshold)
            type(range),allocatable,intent(in) :: rs(:)
            type(range),allocatable :: dr(:)
            type(range),allocatable :: rangeset_cond(:)
            integer :: i,j,used
            character :: op, op1
            integer(int64) :: dv, threshold
            allocate(rangeset_cond(2*size(rs)))
            used = 0
            do i=1,size(rs)
                if (op1 == '>') then
                    dr = condopgt(rs(i), dv, op, threshold)
                else
                    dr = condoplt(rs(i), dv, op, threshold)
                end if
                do j=1,size(dr)
                    rangeset_cond(used + j) = dr(j)
                end do
                used = used + size(dr)
            end do
            rangeset_cond = reshape(rangeset_cond, (/used/))
    end function
    
    function condopgt(r, dv, op, threshold)
            ! acc = acc + dv if acc > threshold
            type(range),intent(in) :: r
            character,intent(in) :: op
            integer(int64),intent(in) :: dv, threshold
            type(range),allocatable :: condopgt(:)
            integer ressize
            type(range) :: rp, rp1, rp2
            ressize = 0
            allocate(condopgt(4))
            if (op == '+') then
                rp = plus(r, -dv)
            end if
            if (op == '-') then
                rp = iminus(r, dv)
            end if

            if (rp%vmin > threshold) then
                  ressize = ressize + 1
                  condopgt(ressize) = rp
            end if
            if (rp%vmin <= threshold .and. rp%vmax > threshold) then
                    if (rp%vmax - rp%vmin + 1 == rp%count) then
                    ! smooth
                         rp%vmin = threshold + 1
                         rp%count = 1 + rp%vmax - rp%vmin
                    else
                         rp%vmin = threshold + 1
                         write(*,*)'!>split-rp - guess!'
                         rp%count = min(1 + rp%vmax - rp%vmin, rp%count)
                    end if
                    ressize = ressize + 1
                    condopgt(ressize) = rp
            end if
            if (r%vmax <= threshold) then
                    ressize = ressize + 1
                    condopgt(ressize) = r
            end if
            if (r%vmax > threshold .and. r%vmin <= threshold) then

                    ressize = ressize + 1
                    condopgt(ressize)%vmin = r%vmin
                    condopgt(ressize)%vmax = threshold ! - 1
                    if (r%vmax - r%vmin + 1 == r%count) then
                            ! smooth
                            condopgt(ressize)%count = condopgt(ressize)%vmax - condopgt(ressize)%vmin + 1
                    else
                         write(*,*)'!>split-r  - guess!'
                            condopgt(ressize)%count = min(condopgt(ressize)%vmax - condopgt(ressize)%vmin + 1, r%count)
                    end if
                         
            end if
            condopgt = reshape(condopgt, (/ressize/))
            if (ressize > 1) then
                call unite(condopgt)
            end if
     end function

     subroutine unite(rs)
            type(range),allocatable,intent(inout) :: rs(:)
            integer(int64) :: vmin,vmax,count
            integer :: i
            !if (unite_enabled == 0) then
            !        return
            !end if
            vmin = rs(1)%vmin
            vmax = rs(1)%vmax
            count = 0
            do i=1,size(rs)
                count = count + rs(i)%count
                vmin = min(rs(i)%vmin, vmin)
                vmax = max(rs(i)%vmax,vmax)
            end do
            if (vmax - vmin + 1 == count) then
            rs(1)%vmin=vmin
            rs(1)%vmax=vmax
            rs(1)%count = count
            rs = reshape(rs, (/1/))
            end if

     end subroutine
                     
     function condoplt(r, dv, op, threshold)
            ! acc = acc + dv if acc < threshold
            type(range),intent(in) :: r
            character,intent(in) :: op
            integer(int64),intent(in) :: dv, threshold
            type(range),allocatable :: condoplt(:)
            integer ressize
            type(range) :: rp, rp1, rp2
            ressize = 0
            allocate(condoplt(4))
            if (op == '+') then
                rp = plus(r, -dv)
            end if
            if (op == '-') then
                rp = iminus(r, dv)
            end if

            if (rp%vmax < threshold) then
                  ressize = ressize + 1
                  condoplt(ressize) = rp
            end if
            if (rp%vmax >= threshold .and. rp%vmin < threshold) then
                    ressize = ressize + 1
                    if (rp%vmax - rp%vmin + 1 == rp%count) then
                    ! smooth
                         rp%vmax = threshold - 1
                         rp%count = 1 + rp%vmax - rp%vmin
                    else
                         rp%vmax = threshold - 1
                         write(*,*)'!<split-rp - guess!'
                         rp%count = min(1 + rp%vmax - rp%vmin, rp%count)
                    end if
                    condoplt(ressize) = rp
            end if
            if (r%vmin >= threshold) then
                    ressize = ressize + 1
                    condoplt(ressize) = r
            end if
            if (r%vmin < threshold .and. r%vmax >= threshold) then
                    ressize = ressize + 1
                    condoplt(ressize)%vmax = r%vmax
                    condoplt(ressize)%vmin = threshold ! + 1
                    if (r%vmax - r%vmin + 1 == r%count) then
                            ! smooth
                            condoplt(ressize)%count = condoplt(ressize)%vmax - condoplt(ressize)%vmin + 1
                    else
                         write(*,*)'!<split-r  - guess!'
                            condoplt(ressize)%count = min(condoplt(ressize)%vmax - condoplt(ressize)%vmin + 1, r%count)
                    end if

            end if
            condoplt = reshape(condoplt, (/ressize/))
            if (ressize > 1) then
                call unite(condoplt)
            end if
     end function
                     



            
end module ranges
