#include "dubeol.h"
#include <assert.h>
#include <stdio.h>

static uint16_t type(Dubeol *s, const char *keys) {
    uint16_t committed = 0;
    for (; *keys; keys++) {
        uint16_t c = dubeol_feed(s,*keys);
        if (c) {
            assert(!committed);
            committed = c;
        }
    }
    return committed;
}

int main(void) {
    // Independent keyboard sequences in Unicode order, including Shift and two-key finals.
    const char *l = "rRseEfaqQtTdwWczxvg";
    const char *v[] = {"k","o","i","O","j","p","u","P","h","hk","ho","hl","y","n","nj","np","nl","b","m","ml","l"};
    const char *t[] = {"","r","R","rt","s","sw","sg","e","f","fr","fa","fq","ft","fx","fv","fg","a","q","qt","t","T","d","w","c","z","x","v","g"};
    unsigned expected = 0xac00;
    for (int i=0;i<19;i++) for (int j=0;j<21;j++) for (int k=0;k<28;k++) {
        Dubeol s = {0};
        assert(!dubeol_feed(&s,l[i]));
        assert(!type(&s,v[j]) && !type(&s,t[k]));
        assert(dubeol_mark(&s)==expected++);
        int n=1;
        for (const char *p=v[j];*p;p++) n++;
        for (const char *p=t[k];*p;p++) n++;
        while (n--) assert(dubeol_erase(&s));
        assert(dubeol_mark(&s)==0 && !dubeol_erase(&s));
    }
    assert(expected==0xd7a4);
    Dubeol s = {0};
    assert(type(&s,"rkqtk")==u'갑' && dubeol_mark(&s)==u'사');
    s=(Dubeol){0};
    assert(type(&s,"dlfrj")==u'일' && dubeol_mark(&s)==u'거');
    s=(Dubeol){0};
    assert(type(&s,"rkrk")==u'가' && dubeol_mark(&s)==u'가');
    s=(Dubeol){0};
    assert(type(&s,"rkEk")==u'가' && dubeol_mark(&s)==u'따');
    s=(Dubeol){0};
    assert(!type(&s,"rhkr") && dubeol_mark(&s)==u'곽');
    assert(dubeol_erase(&s) && dubeol_mark(&s)==u'과');
    assert(dubeol_erase(&s) && dubeol_mark(&s)==u'고');
    s=(Dubeol){0};
    assert(!type(&s,"hk") && dubeol_mark(&s)==u'ㅘ');
    assert(!dubeol_feed(&s,'!') && dubeol_mark(&s)==u'ㅘ');
    assert(dubeol_erase(&s) && dubeol_mark(&s)==u'ㅗ');
    puts("PASS 11172 syllables + erase, final shifts, loose jamo and compound vowels");
}
