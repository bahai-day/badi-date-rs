<?xml version="1.0" encoding="UTF-8"?>
<!-- A made-up territory in GML 3.2: a 10 m square whose outer ring is two
     curve pieces, the second stored backwards, and a 2 m square hole as one
     LinearRing. -->
<FeatureCollection xmlns="http://example.org/app" xmlns:gml="http://www.opengis.net/gml/3.2">
  <featureMember>
    <Territorialområde>
      <område>
        <gml:Surface srsName="urn:ogc:def:crs:EPSG::25833">
          <gml:patches>
            <gml:PolygonPatch>
              <gml:exterior>
                <gml:Ring>
                  <gml:curveMember>
                    <gml:Curve>
                      <gml:segments>
                        <gml:LineStringSegment>
                          <gml:posList>0 0 10 0 10 10</gml:posList>
                        </gml:LineStringSegment>
                      </gml:segments>
                    </gml:Curve>
                  </gml:curveMember>
                  <gml:curveMember>
                    <gml:Curve>
                      <gml:segments>
                        <gml:LineStringSegment>
                          <gml:posList>0 0 0 10 10 10</gml:posList>
                        </gml:LineStringSegment>
                      </gml:segments>
                    </gml:Curve>
                  </gml:curveMember>
                </gml:Ring>
              </gml:exterior>
              <gml:interior>
                <gml:LinearRing>
                  <gml:posList>4 4 4 6 6 6 6 4 4 4</gml:posList>
                </gml:LinearRing>
              </gml:interior>
            </gml:PolygonPatch>
          </gml:patches>
        </gml:Surface>
      </område>
    </Territorialområde>
  </featureMember>
</FeatureCollection>
