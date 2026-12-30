# Erzeugt data/standort.bin für die kleine Karte im QSO-ASSIST aus Natural Earth (gemeinfrei).
# Aufruf: python3 standort.py ORDNER_VON_world-atlas ne_10m_admin_1_states_provinces.geojson ZIEL
# Aufbau: je Ebene u16 Anzahl Linien, je Linie u16 Anzahl Punkte, je Punkt i16 Länge*100, i16 Breite*100.
import json,struct,sys
from shapely.geometry import shape,box,LineString,MultiLineString,Polygon
from shapely.ops import unary_union,linemerge
W,H=456,196
def topo(p,o):
    t=json.load(open(p)); sx,sy=t['transform']['scale']; tx,ty=t['transform']['translate']; A=[]
    for a in t['arcs']:
        x=y=0;l=[]
        for dx,dy in a: x+=dx;y+=dy;l.append((x*sx+tx,y*sy+ty))
        A.append(l)
    def ring(r):
        out=[]
        for i in r:
            q=A[i] if i>=0 else A[~i][::-1]; out+=q[1:] if out else q
        return out
    G=[]
    for g in t['objects'][o]['geometries']:
        ps=[g['arcs']] if g['type']=='Polygon' else g.get('arcs',[])
        for p in ps:
            r=ring(p[0])
            if len(r)<4: continue
            u=[r[0]]; o=0
            for q in r[1:]:
                e=q[0]+o-u[-1][0]
                if e>180: o-=360
                elif e<-180: o+=360
                u.append((q[0]+o,q[1]))
            if abs(u[-1][0]-u[0][0])>300:
                if u[0][1]<-60: continue   # Antarktis
            if min(x for x,_ in u)<-180.01 or max(x for x,_ in u)>180.01:
                from shapely.affinity import translate
                pg=Polygon(u).buffer(0)
                for k in (-360,0,360):
                    c=translate(pg,k).intersection(box(-180,-90,180,90))
                    if not c.is_empty: G.append((g.get('id'),c))
            else: G.append((g.get('id'),Polygon(u,[ring(h) for h in p[1:]]).buffer(0)))
    return G
V={'de':(10.4,51.12,15,23.4),'eu':(13,51,4.1,6),'welt':(0,13.5,W/360,1.35)}
def pr(v,x,y): a=V[v]; return (W/2+(x-a[0])*a[2],H/2-(y-a[1])*a[3])
def frame(v):
    a=V[v]; dx,dy=(W/2+6)/a[2],(H/2+6)/a[3]; return box(a[0]-dx,a[1]-dy,a[0]+dx,a[1]+dy)
def linien(v,geo,tol,amin=0):
    from shapely.ops import transform
    a=V[v]; g=transform(lambda x,y:pr(v,x,y),geo).simplify(tol); out=[]
    def zurueck(c): return [(round((a[0]+(x-W/2)/a[2])*100),round((a[1]-(y-H/2)/a[3])*100)) for x,y in c]
    def walk(g):
        if g.geom_type=='Polygon':
            if g.area>=amin: out.append(zurueck(g.exterior.coords)); [out.append(zurueck(i.coords)) for i in g.interiors if Polygon(i).area>3]
        elif g.geom_type=='LineString': out.append(zurueck(g.coords))
        elif hasattr(g,'geoms'): [walk(x) for x in g.geoms]
    walk(g); return out
P=sys.argv[1]+'/'
c50=topo(P+'countries-50m.json','countries'); c110=topo(P+'countries-110m.json','countries')
def borders(gs,f):
    ids={}
    for i,g in gs:
        g=g.intersection(f)
        if not g.is_empty: ids.setdefault(i,[]).append(g)
    ks=[unary_union(v) for v in ids.values()]
    L=[]
    for a in range(len(ks)):
        for b in range(a):
            if ks[a].intersects(ks[b]):
                x=ks[a].intersection(ks[b])
                L+=[q for q in getattr(x,'geoms',[x]) if q.geom_type=='LineString']
    return linemerge(MultiLineString(L)),unary_union(ks)
E=[]
for v,src,tol in (('de',c50,.2),('eu',c50,.3),('welt',c110,.25)):
    b,l=borders(src,frame(v)); E+=[linien(v,l,tol,1.2),linien(v,b,tol*.8)]
dt=unary_union([g for i,g in c50 if i=='276'])
bl=[shape(f['geometry']).buffer(0) for f in json.load(open(sys.argv[2]))['features'] if f['properties']['adm0_a3']=='DEU']
bb,_=borders(list(enumerate(bl)),frame('de'))
E+=[linien('de',dt,.2,1.2),linien('de',bb,.25)]
lim=lambda x:max(-32768,min(32767,x))
with open(sys.argv[3],'wb') as f:
    for e in E:
        f.write(struct.pack('<H',len(e)))
        for l in e:
            f.write(struct.pack('<H',len(l))+b''.join(struct.pack('<hh',lim(x),lim(y)) for x,y in l))
print([len(e) for e in E],V)
