; ModuleID = 'printf_hello_world/test.c'
source_filename = "printf_hello_world/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [3 x i8] c"%s\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [14 x i8] c"Hello World!\0A\00", align 1, !dbg !7
@.str.2 = private unnamed_addr constant [2 x i8] c"0\00", align 1, !dbg !12
@print_integer.DIGIT = internal constant [17 x i8] c"0123456789abcdef\00", align 16, !dbg !17
@print_integer.DIGIT_UPPER = internal constant [17 x i8] c"0123456789ABCDEF\00", align 16, !dbg !33

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @printf(ptr noundef %0, ...) #0 !dbg !48 {
  %2 = alloca ptr, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !52, metadata !DIExpression()), !dbg !53
  call void @llvm.dbg.declare(metadata ptr %3, metadata !54, metadata !DIExpression()), !dbg !67
  %4 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !68
  call void @llvm.va_start(ptr %4), !dbg !68
  %5 = load ptr, ptr %2, align 8, !dbg !69
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !70
  %7 = call i32 @do_vprintf(ptr noundef @sout, ptr noundef null, ptr noundef %5, ptr noundef %6), !dbg !71
  %8 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !72
  call void @llvm.va_end(ptr %8), !dbg !72
  ret i32 1, !dbg !73
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @do_vprintf(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 !dbg !74 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i8, align 1
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i8, align 1
  %13 = alloca i64, align 8
  %14 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !81, metadata !DIExpression()), !dbg !82
  store ptr %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !83, metadata !DIExpression()), !dbg !84
  store ptr %2, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !85, metadata !DIExpression()), !dbg !86
  store ptr %3, ptr %8, align 8
  call void @llvm.dbg.declare(metadata ptr %8, metadata !87, metadata !DIExpression()), !dbg !88
  call void @llvm.dbg.declare(metadata ptr %9, metadata !89, metadata !DIExpression()), !dbg !90
  call void @llvm.dbg.declare(metadata ptr %10, metadata !91, metadata !DIExpression()), !dbg !92
  call void @llvm.dbg.declare(metadata ptr %11, metadata !93, metadata !DIExpression()), !dbg !94
  call void @llvm.dbg.declare(metadata ptr %12, metadata !95, metadata !DIExpression()), !dbg !96
  call void @llvm.dbg.declare(metadata ptr %13, metadata !97, metadata !DIExpression()), !dbg !99
  call void @llvm.dbg.declare(metadata ptr %14, metadata !100, metadata !DIExpression()), !dbg !101
  br label %15, !dbg !102

15:                                               ; preds = %593, %4
  %16 = load ptr, ptr %7, align 8, !dbg !103
  %17 = load i8, ptr %16, align 1, !dbg !106
  %18 = sext i8 %17 to i32, !dbg !106
  %19 = icmp ne i32 %18, 0, !dbg !107
  br i1 %19, label %20, label %596, !dbg !108

20:                                               ; preds = %15
  %21 = load ptr, ptr %7, align 8, !dbg !109
  %22 = load i8, ptr %21, align 1, !dbg !112
  %23 = sext i8 %22 to i32, !dbg !112
  %24 = icmp ne i32 %23, 37, !dbg !113
  br i1 %24, label %25, label %30, !dbg !114

25:                                               ; preds = %20
  %26 = load ptr, ptr %5, align 8, !dbg !115
  %27 = load ptr, ptr %6, align 8, !dbg !117
  %28 = load ptr, ptr %7, align 8, !dbg !118
  %29 = load i8, ptr %28, align 1, !dbg !119
  call void @put_char(ptr noundef %26, ptr noundef %27, i8 noundef signext %29), !dbg !120
  br label %592, !dbg !121

30:                                               ; preds = %20
  %31 = load ptr, ptr %7, align 8, !dbg !122
  %32 = getelementptr inbounds i8, ptr %31, i32 1, !dbg !122
  store ptr %32, ptr %7, align 8, !dbg !122
  %33 = load ptr, ptr %7, align 8, !dbg !124
  %34 = load i8, ptr %33, align 1, !dbg !125
  %35 = sext i8 %34 to i32, !dbg !125
  switch i32 %35, label %41 [
    i32 45, label %36
    i32 43, label %36
    i32 32, label %36
    i32 48, label %36
  ], !dbg !126

36:                                               ; preds = %30, %30, %30, %30
  %37 = load ptr, ptr %7, align 8, !dbg !127
  %38 = load i8, ptr %37, align 1, !dbg !129
  store i8 %38, ptr %9, align 1, !dbg !130
  %39 = load ptr, ptr %7, align 8, !dbg !131
  %40 = getelementptr inbounds i8, ptr %39, i32 1, !dbg !131
  store ptr %40, ptr %7, align 8, !dbg !131
  br label %42, !dbg !132

41:                                               ; preds = %30
  store i8 0, ptr %9, align 1, !dbg !133
  br label %42, !dbg !134

42:                                               ; preds = %41, %36
  %43 = load ptr, ptr %7, align 8, !dbg !135
  %44 = load i8, ptr %43, align 1, !dbg !137
  %45 = sext i8 %44 to i32, !dbg !137
  %46 = icmp sle i32 48, %45, !dbg !138
  br i1 %46, label %47, label %77, !dbg !139

47:                                               ; preds = %42
  %48 = load ptr, ptr %7, align 8, !dbg !140
  %49 = load i8, ptr %48, align 1, !dbg !141
  %50 = sext i8 %49 to i32, !dbg !141
  %51 = icmp sle i32 %50, 57, !dbg !142
  br i1 %51, label %52, label %77, !dbg !143

52:                                               ; preds = %47
  store i32 0, ptr %10, align 4, !dbg !144
  br label %53, !dbg !146

53:                                               ; preds = %65, %52
  %54 = load ptr, ptr %7, align 8, !dbg !147
  %55 = load i8, ptr %54, align 1, !dbg !148
  %56 = sext i8 %55 to i32, !dbg !148
  %57 = icmp sle i32 48, %56, !dbg !149
  br i1 %57, label %58, label %63, !dbg !150

58:                                               ; preds = %53
  %59 = load ptr, ptr %7, align 8, !dbg !151
  %60 = load i8, ptr %59, align 1, !dbg !152
  %61 = sext i8 %60 to i32, !dbg !152
  %62 = icmp sle i32 %61, 57, !dbg !153
  br label %63

63:                                               ; preds = %58, %53
  %64 = phi i1 [ false, %53 ], [ %62, %58 ], !dbg !154
  br i1 %64, label %65, label %76, !dbg !146

65:                                               ; preds = %63
  %66 = load i32, ptr %10, align 4, !dbg !155
  %67 = mul nsw i32 %66, 10, !dbg !155
  store i32 %67, ptr %10, align 4, !dbg !155
  %68 = load ptr, ptr %7, align 8, !dbg !157
  %69 = load i8, ptr %68, align 1, !dbg !158
  %70 = sext i8 %69 to i32, !dbg !158
  %71 = sub nsw i32 %70, 48, !dbg !159
  %72 = load i32, ptr %10, align 4, !dbg !160
  %73 = add nsw i32 %72, %71, !dbg !160
  store i32 %73, ptr %10, align 4, !dbg !160
  %74 = load ptr, ptr %7, align 8, !dbg !161
  %75 = getelementptr inbounds i8, ptr %74, i32 1, !dbg !161
  store ptr %75, ptr %7, align 8, !dbg !161
  br label %53, !dbg !146, !llvm.loop !162

76:                                               ; preds = %63
  br label %78, !dbg !165

77:                                               ; preds = %47, %42
  store i32 0, ptr %10, align 4, !dbg !166
  br label %78

78:                                               ; preds = %77, %76
  %79 = load ptr, ptr %7, align 8, !dbg !168
  %80 = load i8, ptr %79, align 1, !dbg !170
  %81 = sext i8 %80 to i32, !dbg !170
  %82 = icmp eq i32 %81, 46, !dbg !171
  br i1 %82, label %83, label %110, !dbg !172

83:                                               ; preds = %78
  %84 = load ptr, ptr %7, align 8, !dbg !173
  %85 = getelementptr inbounds i8, ptr %84, i32 1, !dbg !173
  store ptr %85, ptr %7, align 8, !dbg !173
  store i32 0, ptr %11, align 4, !dbg !175
  br label %86, !dbg !176

86:                                               ; preds = %98, %83
  %87 = load ptr, ptr %7, align 8, !dbg !177
  %88 = load i8, ptr %87, align 1, !dbg !178
  %89 = sext i8 %88 to i32, !dbg !178
  %90 = icmp sle i32 48, %89, !dbg !179
  br i1 %90, label %91, label %96, !dbg !180

91:                                               ; preds = %86
  %92 = load ptr, ptr %7, align 8, !dbg !181
  %93 = load i8, ptr %92, align 1, !dbg !182
  %94 = sext i8 %93 to i32, !dbg !182
  %95 = icmp sle i32 %94, 57, !dbg !183
  br label %96

96:                                               ; preds = %91, %86
  %97 = phi i1 [ false, %86 ], [ %95, %91 ], !dbg !184
  br i1 %97, label %98, label %109, !dbg !176

98:                                               ; preds = %96
  %99 = load i32, ptr %11, align 4, !dbg !185
  %100 = mul nsw i32 %99, 10, !dbg !185
  store i32 %100, ptr %11, align 4, !dbg !185
  %101 = load ptr, ptr %7, align 8, !dbg !187
  %102 = load i8, ptr %101, align 1, !dbg !188
  %103 = sext i8 %102 to i32, !dbg !188
  %104 = sub nsw i32 %103, 48, !dbg !189
  %105 = load i32, ptr %11, align 4, !dbg !190
  %106 = add nsw i32 %105, %104, !dbg !190
  store i32 %106, ptr %11, align 4, !dbg !190
  %107 = load ptr, ptr %7, align 8, !dbg !191
  %108 = getelementptr inbounds i8, ptr %107, i32 1, !dbg !191
  store ptr %108, ptr %7, align 8, !dbg !191
  br label %86, !dbg !176, !llvm.loop !192

109:                                              ; preds = %96
  br label %111, !dbg !194

110:                                              ; preds = %78
  store i32 1, ptr %11, align 4, !dbg !195
  br label %111

111:                                              ; preds = %110, %109
  %112 = load ptr, ptr %7, align 8, !dbg !197
  %113 = load i8, ptr %112, align 1, !dbg !198
  %114 = sext i8 %113 to i32, !dbg !198
  switch i32 %114, label %129 [
    i32 104, label %115
    i32 108, label %118
    i32 122, label %118
  ], !dbg !199

115:                                              ; preds = %111
  store i8 104, ptr %12, align 1, !dbg !200
  %116 = load ptr, ptr %7, align 8, !dbg !202
  %117 = getelementptr inbounds i8, ptr %116, i32 1, !dbg !202
  store ptr %117, ptr %7, align 8, !dbg !202
  br label %130, !dbg !203

118:                                              ; preds = %111, %111
  store i8 108, ptr %12, align 1, !dbg !204
  %119 = load ptr, ptr %7, align 8, !dbg !205
  %120 = getelementptr inbounds i8, ptr %119, i32 1, !dbg !205
  store ptr %120, ptr %7, align 8, !dbg !205
  %121 = load ptr, ptr %7, align 8, !dbg !206
  %122 = load i8, ptr %121, align 1, !dbg !208
  %123 = sext i8 %122 to i32, !dbg !208
  %124 = icmp eq i32 %123, 108, !dbg !209
  br i1 %124, label %125, label %128, !dbg !210

125:                                              ; preds = %118
  store i8 76, ptr %12, align 1, !dbg !211
  %126 = load ptr, ptr %7, align 8, !dbg !213
  %127 = getelementptr inbounds i8, ptr %126, i32 1, !dbg !213
  store ptr %127, ptr %7, align 8, !dbg !213
  br label %128, !dbg !214

128:                                              ; preds = %125, %118
  br label %130, !dbg !215

129:                                              ; preds = %111
  store i8 0, ptr %12, align 1, !dbg !216
  br label %130, !dbg !217

130:                                              ; preds = %129, %128, %115
  %131 = load ptr, ptr %7, align 8, !dbg !218
  %132 = load i8, ptr %131, align 1, !dbg !219
  %133 = sext i8 %132 to i32, !dbg !219
  switch i32 %133, label %583 [
    i32 37, label %134
    i32 99, label %137
    i32 117, label %157
    i32 111, label %251
    i32 120, label %345
    i32 88, label %345
    i32 100, label %444
    i32 105, label %444
    i32 112, label %538
    i32 115, label %561
  ], !dbg !220

134:                                              ; preds = %130
  %135 = load ptr, ptr %5, align 8, !dbg !221
  %136 = load ptr, ptr %6, align 8, !dbg !223
  call void @put_char(ptr noundef %135, ptr noundef %136, i8 noundef signext 37), !dbg !224
  br label %590, !dbg !225

137:                                              ; preds = %130
  %138 = load ptr, ptr %5, align 8, !dbg !226
  %139 = load ptr, ptr %6, align 8, !dbg !227
  %140 = load ptr, ptr %8, align 8, !dbg !228
  %141 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 0, !dbg !228
  %142 = load i32, ptr %141, align 8, !dbg !228
  %143 = icmp ule i32 %142, 40, !dbg !228
  br i1 %143, label %144, label %149, !dbg !228

144:                                              ; preds = %137
  %145 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 3, !dbg !228
  %146 = load ptr, ptr %145, align 8, !dbg !228
  %147 = getelementptr i8, ptr %146, i32 %142, !dbg !228
  %148 = add i32 %142, 8, !dbg !228
  store i32 %148, ptr %141, align 8, !dbg !228
  br label %153, !dbg !228

149:                                              ; preds = %137
  %150 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 2, !dbg !228
  %151 = load ptr, ptr %150, align 8, !dbg !228
  %152 = getelementptr i8, ptr %151, i32 8, !dbg !228
  store ptr %152, ptr %150, align 8, !dbg !228
  br label %153, !dbg !228

153:                                              ; preds = %149, %144
  %154 = phi ptr [ %147, %144 ], [ %151, %149 ], !dbg !228
  %155 = load i32, ptr %154, align 4, !dbg !228
  %156 = trunc i32 %155 to i8, !dbg !229
  call void @put_char(ptr noundef %138, ptr noundef %139, i8 noundef signext %156), !dbg !230
  br label %590, !dbg !231

157:                                              ; preds = %130
  %158 = load i8, ptr %12, align 1, !dbg !232
  %159 = sext i8 %158 to i32, !dbg !232
  %160 = icmp eq i32 %159, 76, !dbg !234
  br i1 %160, label %161, label %178, !dbg !235

161:                                              ; preds = %157
  %162 = load ptr, ptr %8, align 8, !dbg !236
  %163 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 0, !dbg !236
  %164 = load i32, ptr %163, align 8, !dbg !236
  %165 = icmp ule i32 %164, 40, !dbg !236
  br i1 %165, label %166, label %171, !dbg !236

166:                                              ; preds = %161
  %167 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 3, !dbg !236
  %168 = load ptr, ptr %167, align 8, !dbg !236
  %169 = getelementptr i8, ptr %168, i32 %164, !dbg !236
  %170 = add i32 %164, 8, !dbg !236
  store i32 %170, ptr %163, align 8, !dbg !236
  br label %175, !dbg !236

171:                                              ; preds = %161
  %172 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 2, !dbg !236
  %173 = load ptr, ptr %172, align 8, !dbg !236
  %174 = getelementptr i8, ptr %173, i32 8, !dbg !236
  store ptr %174, ptr %172, align 8, !dbg !236
  br label %175, !dbg !236

175:                                              ; preds = %171, %166
  %176 = phi ptr [ %169, %166 ], [ %173, %171 ], !dbg !236
  %177 = load i64, ptr %176, align 8, !dbg !236
  store i64 %177, ptr %13, align 8, !dbg !238
  br label %242, !dbg !239

178:                                              ; preds = %157
  %179 = load i8, ptr %12, align 1, !dbg !240
  %180 = sext i8 %179 to i32, !dbg !240
  %181 = icmp eq i32 %180, 108, !dbg !242
  br i1 %181, label %182, label %199, !dbg !243

182:                                              ; preds = %178
  %183 = load ptr, ptr %8, align 8, !dbg !244
  %184 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 0, !dbg !244
  %185 = load i32, ptr %184, align 8, !dbg !244
  %186 = icmp ule i32 %185, 40, !dbg !244
  br i1 %186, label %187, label %192, !dbg !244

187:                                              ; preds = %182
  %188 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 3, !dbg !244
  %189 = load ptr, ptr %188, align 8, !dbg !244
  %190 = getelementptr i8, ptr %189, i32 %185, !dbg !244
  %191 = add i32 %185, 8, !dbg !244
  store i32 %191, ptr %184, align 8, !dbg !244
  br label %196, !dbg !244

192:                                              ; preds = %182
  %193 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 2, !dbg !244
  %194 = load ptr, ptr %193, align 8, !dbg !244
  %195 = getelementptr i8, ptr %194, i32 8, !dbg !244
  store ptr %195, ptr %193, align 8, !dbg !244
  br label %196, !dbg !244

196:                                              ; preds = %192, %187
  %197 = phi ptr [ %190, %187 ], [ %194, %192 ], !dbg !244
  %198 = load i64, ptr %197, align 8, !dbg !244
  store i64 %198, ptr %13, align 8, !dbg !246
  br label %241, !dbg !247

199:                                              ; preds = %178
  %200 = load i8, ptr %12, align 1, !dbg !248
  %201 = sext i8 %200 to i32, !dbg !248
  %202 = icmp eq i32 %201, 104, !dbg !250
  br i1 %202, label %203, label %222, !dbg !251

203:                                              ; preds = %199
  %204 = load ptr, ptr %8, align 8, !dbg !252
  %205 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 0, !dbg !252
  %206 = load i32, ptr %205, align 8, !dbg !252
  %207 = icmp ule i32 %206, 40, !dbg !252
  br i1 %207, label %208, label %213, !dbg !252

208:                                              ; preds = %203
  %209 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 3, !dbg !252
  %210 = load ptr, ptr %209, align 8, !dbg !252
  %211 = getelementptr i8, ptr %210, i32 %206, !dbg !252
  %212 = add i32 %206, 8, !dbg !252
  store i32 %212, ptr %205, align 8, !dbg !252
  br label %217, !dbg !252

213:                                              ; preds = %203
  %214 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 2, !dbg !252
  %215 = load ptr, ptr %214, align 8, !dbg !252
  %216 = getelementptr i8, ptr %215, i32 8, !dbg !252
  store ptr %216, ptr %214, align 8, !dbg !252
  br label %217, !dbg !252

217:                                              ; preds = %213, %208
  %218 = phi ptr [ %211, %208 ], [ %215, %213 ], !dbg !252
  %219 = load i32, ptr %218, align 4, !dbg !252
  %220 = trunc i32 %219 to i16, !dbg !254
  %221 = zext i16 %220 to i64, !dbg !254
  store i64 %221, ptr %13, align 8, !dbg !255
  br label %240, !dbg !256

222:                                              ; preds = %199
  %223 = load ptr, ptr %8, align 8, !dbg !257
  %224 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 0, !dbg !257
  %225 = load i32, ptr %224, align 8, !dbg !257
  %226 = icmp ule i32 %225, 40, !dbg !257
  br i1 %226, label %227, label %232, !dbg !257

227:                                              ; preds = %222
  %228 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 3, !dbg !257
  %229 = load ptr, ptr %228, align 8, !dbg !257
  %230 = getelementptr i8, ptr %229, i32 %225, !dbg !257
  %231 = add i32 %225, 8, !dbg !257
  store i32 %231, ptr %224, align 8, !dbg !257
  br label %236, !dbg !257

232:                                              ; preds = %222
  %233 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 2, !dbg !257
  %234 = load ptr, ptr %233, align 8, !dbg !257
  %235 = getelementptr i8, ptr %234, i32 8, !dbg !257
  store ptr %235, ptr %233, align 8, !dbg !257
  br label %236, !dbg !257

236:                                              ; preds = %232, %227
  %237 = phi ptr [ %230, %227 ], [ %234, %232 ], !dbg !257
  %238 = load i32, ptr %237, align 4, !dbg !257
  %239 = zext i32 %238 to i64, !dbg !257
  store i64 %239, ptr %13, align 8, !dbg !259
  br label %240

240:                                              ; preds = %236, %217
  br label %241

241:                                              ; preds = %240, %196
  br label %242

242:                                              ; preds = %241, %175
  %243 = load ptr, ptr %5, align 8, !dbg !260
  %244 = load ptr, ptr %6, align 8, !dbg !261
  %245 = load i8, ptr %9, align 1, !dbg !262
  %246 = load i32, ptr %10, align 4, !dbg !263
  %247 = sext i32 %246 to i64, !dbg !263
  %248 = load i32, ptr %11, align 4, !dbg !264
  %249 = sext i32 %248 to i64, !dbg !264
  %250 = load i64, ptr %13, align 8, !dbg !265
  call void @print_formated_integer(ptr noundef %243, ptr noundef %244, i8 noundef signext %245, i64 noundef %247, i64 noundef %249, i32 noundef 0, i64 noundef %250, i32 noundef 10, i32 noundef 0), !dbg !266
  br label %590, !dbg !267

251:                                              ; preds = %130
  %252 = load i8, ptr %12, align 1, !dbg !268
  %253 = sext i8 %252 to i32, !dbg !268
  %254 = icmp eq i32 %253, 76, !dbg !270
  br i1 %254, label %255, label %272, !dbg !271

255:                                              ; preds = %251
  %256 = load ptr, ptr %8, align 8, !dbg !272
  %257 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 0, !dbg !272
  %258 = load i32, ptr %257, align 8, !dbg !272
  %259 = icmp ule i32 %258, 40, !dbg !272
  br i1 %259, label %260, label %265, !dbg !272

260:                                              ; preds = %255
  %261 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 3, !dbg !272
  %262 = load ptr, ptr %261, align 8, !dbg !272
  %263 = getelementptr i8, ptr %262, i32 %258, !dbg !272
  %264 = add i32 %258, 8, !dbg !272
  store i32 %264, ptr %257, align 8, !dbg !272
  br label %269, !dbg !272

265:                                              ; preds = %255
  %266 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 2, !dbg !272
  %267 = load ptr, ptr %266, align 8, !dbg !272
  %268 = getelementptr i8, ptr %267, i32 8, !dbg !272
  store ptr %268, ptr %266, align 8, !dbg !272
  br label %269, !dbg !272

269:                                              ; preds = %265, %260
  %270 = phi ptr [ %263, %260 ], [ %267, %265 ], !dbg !272
  %271 = load i64, ptr %270, align 8, !dbg !272
  store i64 %271, ptr %13, align 8, !dbg !274
  br label %336, !dbg !275

272:                                              ; preds = %251
  %273 = load i8, ptr %12, align 1, !dbg !276
  %274 = sext i8 %273 to i32, !dbg !276
  %275 = icmp eq i32 %274, 108, !dbg !278
  br i1 %275, label %276, label %293, !dbg !279

276:                                              ; preds = %272
  %277 = load ptr, ptr %8, align 8, !dbg !280
  %278 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 0, !dbg !280
  %279 = load i32, ptr %278, align 8, !dbg !280
  %280 = icmp ule i32 %279, 40, !dbg !280
  br i1 %280, label %281, label %286, !dbg !280

281:                                              ; preds = %276
  %282 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 3, !dbg !280
  %283 = load ptr, ptr %282, align 8, !dbg !280
  %284 = getelementptr i8, ptr %283, i32 %279, !dbg !280
  %285 = add i32 %279, 8, !dbg !280
  store i32 %285, ptr %278, align 8, !dbg !280
  br label %290, !dbg !280

286:                                              ; preds = %276
  %287 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 2, !dbg !280
  %288 = load ptr, ptr %287, align 8, !dbg !280
  %289 = getelementptr i8, ptr %288, i32 8, !dbg !280
  store ptr %289, ptr %287, align 8, !dbg !280
  br label %290, !dbg !280

290:                                              ; preds = %286, %281
  %291 = phi ptr [ %284, %281 ], [ %288, %286 ], !dbg !280
  %292 = load i64, ptr %291, align 8, !dbg !280
  store i64 %292, ptr %13, align 8, !dbg !282
  br label %335, !dbg !283

293:                                              ; preds = %272
  %294 = load i8, ptr %12, align 1, !dbg !284
  %295 = sext i8 %294 to i32, !dbg !284
  %296 = icmp eq i32 %295, 104, !dbg !286
  br i1 %296, label %297, label %316, !dbg !287

297:                                              ; preds = %293
  %298 = load ptr, ptr %8, align 8, !dbg !288
  %299 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 0, !dbg !288
  %300 = load i32, ptr %299, align 8, !dbg !288
  %301 = icmp ule i32 %300, 40, !dbg !288
  br i1 %301, label %302, label %307, !dbg !288

302:                                              ; preds = %297
  %303 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 3, !dbg !288
  %304 = load ptr, ptr %303, align 8, !dbg !288
  %305 = getelementptr i8, ptr %304, i32 %300, !dbg !288
  %306 = add i32 %300, 8, !dbg !288
  store i32 %306, ptr %299, align 8, !dbg !288
  br label %311, !dbg !288

307:                                              ; preds = %297
  %308 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 2, !dbg !288
  %309 = load ptr, ptr %308, align 8, !dbg !288
  %310 = getelementptr i8, ptr %309, i32 8, !dbg !288
  store ptr %310, ptr %308, align 8, !dbg !288
  br label %311, !dbg !288

311:                                              ; preds = %307, %302
  %312 = phi ptr [ %305, %302 ], [ %309, %307 ], !dbg !288
  %313 = load i32, ptr %312, align 4, !dbg !288
  %314 = trunc i32 %313 to i16, !dbg !290
  %315 = zext i16 %314 to i64, !dbg !290
  store i64 %315, ptr %13, align 8, !dbg !291
  br label %334, !dbg !292

316:                                              ; preds = %293
  %317 = load ptr, ptr %8, align 8, !dbg !293
  %318 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 0, !dbg !293
  %319 = load i32, ptr %318, align 8, !dbg !293
  %320 = icmp ule i32 %319, 40, !dbg !293
  br i1 %320, label %321, label %326, !dbg !293

321:                                              ; preds = %316
  %322 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 3, !dbg !293
  %323 = load ptr, ptr %322, align 8, !dbg !293
  %324 = getelementptr i8, ptr %323, i32 %319, !dbg !293
  %325 = add i32 %319, 8, !dbg !293
  store i32 %325, ptr %318, align 8, !dbg !293
  br label %330, !dbg !293

326:                                              ; preds = %316
  %327 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 2, !dbg !293
  %328 = load ptr, ptr %327, align 8, !dbg !293
  %329 = getelementptr i8, ptr %328, i32 8, !dbg !293
  store ptr %329, ptr %327, align 8, !dbg !293
  br label %330, !dbg !293

330:                                              ; preds = %326, %321
  %331 = phi ptr [ %324, %321 ], [ %328, %326 ], !dbg !293
  %332 = load i32, ptr %331, align 4, !dbg !293
  %333 = zext i32 %332 to i64, !dbg !293
  store i64 %333, ptr %13, align 8, !dbg !295
  br label %334

334:                                              ; preds = %330, %311
  br label %335

335:                                              ; preds = %334, %290
  br label %336

336:                                              ; preds = %335, %269
  %337 = load ptr, ptr %5, align 8, !dbg !296
  %338 = load ptr, ptr %6, align 8, !dbg !297
  %339 = load i8, ptr %9, align 1, !dbg !298
  %340 = load i32, ptr %10, align 4, !dbg !299
  %341 = sext i32 %340 to i64, !dbg !299
  %342 = load i32, ptr %11, align 4, !dbg !300
  %343 = sext i32 %342 to i64, !dbg !300
  %344 = load i64, ptr %13, align 8, !dbg !301
  call void @print_formated_integer(ptr noundef %337, ptr noundef %338, i8 noundef signext %339, i64 noundef %341, i64 noundef %343, i32 noundef 0, i64 noundef %344, i32 noundef 8, i32 noundef 0), !dbg !302
  br label %590, !dbg !303

345:                                              ; preds = %130, %130
  %346 = load i8, ptr %12, align 1, !dbg !304
  %347 = sext i8 %346 to i32, !dbg !304
  %348 = icmp eq i32 %347, 76, !dbg !306
  br i1 %348, label %349, label %366, !dbg !307

349:                                              ; preds = %345
  %350 = load ptr, ptr %8, align 8, !dbg !308
  %351 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 0, !dbg !308
  %352 = load i32, ptr %351, align 8, !dbg !308
  %353 = icmp ule i32 %352, 40, !dbg !308
  br i1 %353, label %354, label %359, !dbg !308

354:                                              ; preds = %349
  %355 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 3, !dbg !308
  %356 = load ptr, ptr %355, align 8, !dbg !308
  %357 = getelementptr i8, ptr %356, i32 %352, !dbg !308
  %358 = add i32 %352, 8, !dbg !308
  store i32 %358, ptr %351, align 8, !dbg !308
  br label %363, !dbg !308

359:                                              ; preds = %349
  %360 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 2, !dbg !308
  %361 = load ptr, ptr %360, align 8, !dbg !308
  %362 = getelementptr i8, ptr %361, i32 8, !dbg !308
  store ptr %362, ptr %360, align 8, !dbg !308
  br label %363, !dbg !308

363:                                              ; preds = %359, %354
  %364 = phi ptr [ %357, %354 ], [ %361, %359 ], !dbg !308
  %365 = load i64, ptr %364, align 8, !dbg !308
  store i64 %365, ptr %13, align 8, !dbg !310
  br label %430, !dbg !311

366:                                              ; preds = %345
  %367 = load i8, ptr %12, align 1, !dbg !312
  %368 = sext i8 %367 to i32, !dbg !312
  %369 = icmp eq i32 %368, 108, !dbg !314
  br i1 %369, label %370, label %387, !dbg !315

370:                                              ; preds = %366
  %371 = load ptr, ptr %8, align 8, !dbg !316
  %372 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 0, !dbg !316
  %373 = load i32, ptr %372, align 8, !dbg !316
  %374 = icmp ule i32 %373, 40, !dbg !316
  br i1 %374, label %375, label %380, !dbg !316

375:                                              ; preds = %370
  %376 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 3, !dbg !316
  %377 = load ptr, ptr %376, align 8, !dbg !316
  %378 = getelementptr i8, ptr %377, i32 %373, !dbg !316
  %379 = add i32 %373, 8, !dbg !316
  store i32 %379, ptr %372, align 8, !dbg !316
  br label %384, !dbg !316

380:                                              ; preds = %370
  %381 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 2, !dbg !316
  %382 = load ptr, ptr %381, align 8, !dbg !316
  %383 = getelementptr i8, ptr %382, i32 8, !dbg !316
  store ptr %383, ptr %381, align 8, !dbg !316
  br label %384, !dbg !316

384:                                              ; preds = %380, %375
  %385 = phi ptr [ %378, %375 ], [ %382, %380 ], !dbg !316
  %386 = load i64, ptr %385, align 8, !dbg !316
  store i64 %386, ptr %13, align 8, !dbg !318
  br label %429, !dbg !319

387:                                              ; preds = %366
  %388 = load i8, ptr %12, align 1, !dbg !320
  %389 = sext i8 %388 to i32, !dbg !320
  %390 = icmp eq i32 %389, 104, !dbg !322
  br i1 %390, label %391, label %410, !dbg !323

391:                                              ; preds = %387
  %392 = load ptr, ptr %8, align 8, !dbg !324
  %393 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 0, !dbg !324
  %394 = load i32, ptr %393, align 8, !dbg !324
  %395 = icmp ule i32 %394, 40, !dbg !324
  br i1 %395, label %396, label %401, !dbg !324

396:                                              ; preds = %391
  %397 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 3, !dbg !324
  %398 = load ptr, ptr %397, align 8, !dbg !324
  %399 = getelementptr i8, ptr %398, i32 %394, !dbg !324
  %400 = add i32 %394, 8, !dbg !324
  store i32 %400, ptr %393, align 8, !dbg !324
  br label %405, !dbg !324

401:                                              ; preds = %391
  %402 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 2, !dbg !324
  %403 = load ptr, ptr %402, align 8, !dbg !324
  %404 = getelementptr i8, ptr %403, i32 8, !dbg !324
  store ptr %404, ptr %402, align 8, !dbg !324
  br label %405, !dbg !324

405:                                              ; preds = %401, %396
  %406 = phi ptr [ %399, %396 ], [ %403, %401 ], !dbg !324
  %407 = load i32, ptr %406, align 4, !dbg !324
  %408 = trunc i32 %407 to i16, !dbg !326
  %409 = zext i16 %408 to i64, !dbg !326
  store i64 %409, ptr %13, align 8, !dbg !327
  br label %428, !dbg !328

410:                                              ; preds = %387
  %411 = load ptr, ptr %8, align 8, !dbg !329
  %412 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 0, !dbg !329
  %413 = load i32, ptr %412, align 8, !dbg !329
  %414 = icmp ule i32 %413, 40, !dbg !329
  br i1 %414, label %415, label %420, !dbg !329

415:                                              ; preds = %410
  %416 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 3, !dbg !329
  %417 = load ptr, ptr %416, align 8, !dbg !329
  %418 = getelementptr i8, ptr %417, i32 %413, !dbg !329
  %419 = add i32 %413, 8, !dbg !329
  store i32 %419, ptr %412, align 8, !dbg !329
  br label %424, !dbg !329

420:                                              ; preds = %410
  %421 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 2, !dbg !329
  %422 = load ptr, ptr %421, align 8, !dbg !329
  %423 = getelementptr i8, ptr %422, i32 8, !dbg !329
  store ptr %423, ptr %421, align 8, !dbg !329
  br label %424, !dbg !329

424:                                              ; preds = %420, %415
  %425 = phi ptr [ %418, %415 ], [ %422, %420 ], !dbg !329
  %426 = load i32, ptr %425, align 4, !dbg !329
  %427 = zext i32 %426 to i64, !dbg !329
  store i64 %427, ptr %13, align 8, !dbg !331
  br label %428

428:                                              ; preds = %424, %405
  br label %429

429:                                              ; preds = %428, %384
  br label %430

430:                                              ; preds = %429, %363
  %431 = load ptr, ptr %5, align 8, !dbg !332
  %432 = load ptr, ptr %6, align 8, !dbg !333
  %433 = load i8, ptr %9, align 1, !dbg !334
  %434 = load i32, ptr %10, align 4, !dbg !335
  %435 = sext i32 %434 to i64, !dbg !335
  %436 = load i32, ptr %11, align 4, !dbg !336
  %437 = sext i32 %436 to i64, !dbg !336
  %438 = load i64, ptr %13, align 8, !dbg !337
  %439 = load ptr, ptr %7, align 8, !dbg !338
  %440 = load i8, ptr %439, align 1, !dbg !339
  %441 = sext i8 %440 to i32, !dbg !339
  %442 = icmp eq i32 %441, 88, !dbg !340
  %443 = zext i1 %442 to i32, !dbg !340
  call void @print_formated_integer(ptr noundef %431, ptr noundef %432, i8 noundef signext %433, i64 noundef %435, i64 noundef %437, i32 noundef 0, i64 noundef %438, i32 noundef 16, i32 noundef %443), !dbg !341
  br label %590, !dbg !342

444:                                              ; preds = %130, %130
  %445 = load i8, ptr %12, align 1, !dbg !343
  %446 = sext i8 %445 to i32, !dbg !343
  %447 = icmp eq i32 %446, 76, !dbg !345
  br i1 %447, label %448, label %465, !dbg !346

448:                                              ; preds = %444
  %449 = load ptr, ptr %8, align 8, !dbg !347
  %450 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 0, !dbg !347
  %451 = load i32, ptr %450, align 8, !dbg !347
  %452 = icmp ule i32 %451, 40, !dbg !347
  br i1 %452, label %453, label %458, !dbg !347

453:                                              ; preds = %448
  %454 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 3, !dbg !347
  %455 = load ptr, ptr %454, align 8, !dbg !347
  %456 = getelementptr i8, ptr %455, i32 %451, !dbg !347
  %457 = add i32 %451, 8, !dbg !347
  store i32 %457, ptr %450, align 8, !dbg !347
  br label %462, !dbg !347

458:                                              ; preds = %448
  %459 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 2, !dbg !347
  %460 = load ptr, ptr %459, align 8, !dbg !347
  %461 = getelementptr i8, ptr %460, i32 8, !dbg !347
  store ptr %461, ptr %459, align 8, !dbg !347
  br label %462, !dbg !347

462:                                              ; preds = %458, %453
  %463 = phi ptr [ %456, %453 ], [ %460, %458 ], !dbg !347
  %464 = load i64, ptr %463, align 8, !dbg !347
  store i64 %464, ptr %13, align 8, !dbg !349
  br label %529, !dbg !350

465:                                              ; preds = %444
  %466 = load i8, ptr %12, align 1, !dbg !351
  %467 = sext i8 %466 to i32, !dbg !351
  %468 = icmp eq i32 %467, 108, !dbg !353
  br i1 %468, label %469, label %486, !dbg !354

469:                                              ; preds = %465
  %470 = load ptr, ptr %8, align 8, !dbg !355
  %471 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 0, !dbg !355
  %472 = load i32, ptr %471, align 8, !dbg !355
  %473 = icmp ule i32 %472, 40, !dbg !355
  br i1 %473, label %474, label %479, !dbg !355

474:                                              ; preds = %469
  %475 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 3, !dbg !355
  %476 = load ptr, ptr %475, align 8, !dbg !355
  %477 = getelementptr i8, ptr %476, i32 %472, !dbg !355
  %478 = add i32 %472, 8, !dbg !355
  store i32 %478, ptr %471, align 8, !dbg !355
  br label %483, !dbg !355

479:                                              ; preds = %469
  %480 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 2, !dbg !355
  %481 = load ptr, ptr %480, align 8, !dbg !355
  %482 = getelementptr i8, ptr %481, i32 8, !dbg !355
  store ptr %482, ptr %480, align 8, !dbg !355
  br label %483, !dbg !355

483:                                              ; preds = %479, %474
  %484 = phi ptr [ %477, %474 ], [ %481, %479 ], !dbg !355
  %485 = load i64, ptr %484, align 8, !dbg !355
  store i64 %485, ptr %13, align 8, !dbg !357
  br label %528, !dbg !358

486:                                              ; preds = %465
  %487 = load i8, ptr %12, align 1, !dbg !359
  %488 = sext i8 %487 to i32, !dbg !359
  %489 = icmp eq i32 %488, 104, !dbg !361
  br i1 %489, label %490, label %509, !dbg !362

490:                                              ; preds = %486
  %491 = load ptr, ptr %8, align 8, !dbg !363
  %492 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 0, !dbg !363
  %493 = load i32, ptr %492, align 8, !dbg !363
  %494 = icmp ule i32 %493, 40, !dbg !363
  br i1 %494, label %495, label %500, !dbg !363

495:                                              ; preds = %490
  %496 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 3, !dbg !363
  %497 = load ptr, ptr %496, align 8, !dbg !363
  %498 = getelementptr i8, ptr %497, i32 %493, !dbg !363
  %499 = add i32 %493, 8, !dbg !363
  store i32 %499, ptr %492, align 8, !dbg !363
  br label %504, !dbg !363

500:                                              ; preds = %490
  %501 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 2, !dbg !363
  %502 = load ptr, ptr %501, align 8, !dbg !363
  %503 = getelementptr i8, ptr %502, i32 8, !dbg !363
  store ptr %503, ptr %501, align 8, !dbg !363
  br label %504, !dbg !363

504:                                              ; preds = %500, %495
  %505 = phi ptr [ %498, %495 ], [ %502, %500 ], !dbg !363
  %506 = load i32, ptr %505, align 4, !dbg !363
  %507 = trunc i32 %506 to i16, !dbg !365
  %508 = sext i16 %507 to i64, !dbg !365
  store i64 %508, ptr %13, align 8, !dbg !366
  br label %527, !dbg !367

509:                                              ; preds = %486
  %510 = load ptr, ptr %8, align 8, !dbg !368
  %511 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 0, !dbg !368
  %512 = load i32, ptr %511, align 8, !dbg !368
  %513 = icmp ule i32 %512, 40, !dbg !368
  br i1 %513, label %514, label %519, !dbg !368

514:                                              ; preds = %509
  %515 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 3, !dbg !368
  %516 = load ptr, ptr %515, align 8, !dbg !368
  %517 = getelementptr i8, ptr %516, i32 %512, !dbg !368
  %518 = add i32 %512, 8, !dbg !368
  store i32 %518, ptr %511, align 8, !dbg !368
  br label %523, !dbg !368

519:                                              ; preds = %509
  %520 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 2, !dbg !368
  %521 = load ptr, ptr %520, align 8, !dbg !368
  %522 = getelementptr i8, ptr %521, i32 8, !dbg !368
  store ptr %522, ptr %520, align 8, !dbg !368
  br label %523, !dbg !368

523:                                              ; preds = %519, %514
  %524 = phi ptr [ %517, %514 ], [ %521, %519 ], !dbg !368
  %525 = load i32, ptr %524, align 4, !dbg !368
  %526 = sext i32 %525 to i64, !dbg !368
  store i64 %526, ptr %13, align 8, !dbg !370
  br label %527

527:                                              ; preds = %523, %504
  br label %528

528:                                              ; preds = %527, %483
  br label %529

529:                                              ; preds = %528, %462
  %530 = load ptr, ptr %5, align 8, !dbg !371
  %531 = load ptr, ptr %6, align 8, !dbg !372
  %532 = load i8, ptr %9, align 1, !dbg !373
  %533 = load i32, ptr %10, align 4, !dbg !374
  %534 = sext i32 %533 to i64, !dbg !374
  %535 = load i32, ptr %11, align 4, !dbg !375
  %536 = sext i32 %535 to i64, !dbg !375
  %537 = load i64, ptr %13, align 8, !dbg !376
  call void @print_formated_integer(ptr noundef %530, ptr noundef %531, i8 noundef signext %532, i64 noundef %534, i64 noundef %536, i32 noundef 1, i64 noundef %537, i32 noundef 10, i32 noundef 0), !dbg !377
  br label %590, !dbg !378

538:                                              ; preds = %130
  %539 = load ptr, ptr %8, align 8, !dbg !379
  %540 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 0, !dbg !379
  %541 = load i32, ptr %540, align 8, !dbg !379
  %542 = icmp ule i32 %541, 40, !dbg !379
  br i1 %542, label %543, label %548, !dbg !379

543:                                              ; preds = %538
  %544 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 3, !dbg !379
  %545 = load ptr, ptr %544, align 8, !dbg !379
  %546 = getelementptr i8, ptr %545, i32 %541, !dbg !379
  %547 = add i32 %541, 8, !dbg !379
  store i32 %547, ptr %540, align 8, !dbg !379
  br label %552, !dbg !379

548:                                              ; preds = %538
  %549 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 2, !dbg !379
  %550 = load ptr, ptr %549, align 8, !dbg !379
  %551 = getelementptr i8, ptr %550, i32 8, !dbg !379
  store ptr %551, ptr %549, align 8, !dbg !379
  br label %552, !dbg !379

552:                                              ; preds = %548, %543
  %553 = phi ptr [ %546, %543 ], [ %550, %548 ], !dbg !379
  %554 = load ptr, ptr %553, align 8, !dbg !379
  store ptr %554, ptr %14, align 8, !dbg !380
  %555 = load ptr, ptr %5, align 8, !dbg !381
  %556 = load ptr, ptr %6, align 8, !dbg !382
  %557 = load i32, ptr %10, align 4, !dbg !383
  %558 = sext i32 %557 to i64, !dbg !383
  %559 = load ptr, ptr %14, align 8, !dbg !384
  %560 = ptrtoint ptr %559 to i64, !dbg !385
  call void @print_formated_integer(ptr noundef %555, ptr noundef %556, i8 noundef signext 48, i64 noundef %558, i64 noundef 16, i32 noundef 0, i64 noundef %560, i32 noundef 16, i32 noundef 0), !dbg !386
  br label %590, !dbg !387

561:                                              ; preds = %130
  %562 = load ptr, ptr %8, align 8, !dbg !388
  %563 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 0, !dbg !388
  %564 = load i32, ptr %563, align 8, !dbg !388
  %565 = icmp ule i32 %564, 40, !dbg !388
  br i1 %565, label %566, label %571, !dbg !388

566:                                              ; preds = %561
  %567 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 3, !dbg !388
  %568 = load ptr, ptr %567, align 8, !dbg !388
  %569 = getelementptr i8, ptr %568, i32 %564, !dbg !388
  %570 = add i32 %564, 8, !dbg !388
  store i32 %570, ptr %563, align 8, !dbg !388
  br label %575, !dbg !388

571:                                              ; preds = %561
  %572 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 2, !dbg !388
  %573 = load ptr, ptr %572, align 8, !dbg !388
  %574 = getelementptr i8, ptr %573, i32 8, !dbg !388
  store ptr %574, ptr %572, align 8, !dbg !388
  br label %575, !dbg !388

575:                                              ; preds = %571, %566
  %576 = phi ptr [ %569, %566 ], [ %573, %571 ], !dbg !388
  %577 = load ptr, ptr %576, align 8, !dbg !388
  store ptr %577, ptr %14, align 8, !dbg !389
  %578 = load ptr, ptr %5, align 8, !dbg !390
  %579 = load ptr, ptr %6, align 8, !dbg !391
  %580 = load i8, ptr %9, align 1, !dbg !392
  %581 = load i32, ptr %10, align 4, !dbg !393
  %582 = load ptr, ptr %14, align 8, !dbg !394
  call void @print_formated_string(ptr noundef %578, ptr noundef %579, i8 noundef signext %580, i32 noundef %581, ptr noundef %582), !dbg !395
  br label %590, !dbg !396

583:                                              ; preds = %130
  %584 = load ptr, ptr %5, align 8, !dbg !397
  %585 = load ptr, ptr %6, align 8, !dbg !398
  call void @put_char(ptr noundef %584, ptr noundef %585, i8 noundef signext 37), !dbg !399
  %586 = load ptr, ptr %5, align 8, !dbg !400
  %587 = load ptr, ptr %6, align 8, !dbg !401
  %588 = load ptr, ptr %7, align 8, !dbg !402
  %589 = load i8, ptr %588, align 1, !dbg !403
  call void @put_char(ptr noundef %586, ptr noundef %587, i8 noundef signext %589), !dbg !404
  br label %590, !dbg !405

590:                                              ; preds = %583, %575, %552, %529, %430, %336, %242, %153, %134
  %591 = load i32, ptr %11, align 4, !dbg !406
  br label %592

592:                                              ; preds = %590, %25
  br label %593, !dbg !407

593:                                              ; preds = %592
  %594 = load ptr, ptr %7, align 8, !dbg !408
  %595 = getelementptr inbounds i8, ptr %594, i32 1, !dbg !408
  store ptr %595, ptr %7, align 8, !dbg !408
  br label %15, !dbg !409, !llvm.loop !410

596:                                              ; preds = %15
  ret i32 0, !dbg !412
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @sout(ptr noundef %0, i8 noundef signext %1) #0 !dbg !413 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !414, metadata !DIExpression()), !dbg !415
  store i8 %1, ptr %4, align 1
  call void @llvm.dbg.declare(metadata ptr %4, metadata !416, metadata !DIExpression()), !dbg !417
  %5 = call i64 @write(i32 noundef 1, ptr noundef %4, i64 noundef 1), !dbg !418
  ret void, !dbg !419
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !420 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !424, metadata !DIExpression()), !dbg !425
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !426, metadata !DIExpression()), !dbg !427
  %6 = call i32 (ptr, ...) @printf(ptr noundef @.str, ptr noundef @.str.1), !dbg !428
  ret i32 0, !dbg !429
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @put_char(ptr noundef %0, ptr noundef %1, i8 noundef signext %2) #0 !dbg !430 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !433, metadata !DIExpression()), !dbg !434
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !435, metadata !DIExpression()), !dbg !436
  store i8 %2, ptr %6, align 1
  call void @llvm.dbg.declare(metadata ptr %6, metadata !437, metadata !DIExpression()), !dbg !438
  %7 = load ptr, ptr %4, align 8, !dbg !439
  %8 = load ptr, ptr %5, align 8, !dbg !440
  %9 = load i8, ptr %6, align 1, !dbg !441
  call void %7(ptr noundef %8, i8 noundef signext %9), !dbg !442
  ret void, !dbg !443
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_integer(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i64 noundef %3, i64 noundef %4, i32 noundef %5, i64 noundef %6, i32 noundef %7, i32 noundef %8) #0 !dbg !444 {
  %10 = alloca ptr, align 8
  %11 = alloca ptr, align 8
  %12 = alloca i8, align 1
  %13 = alloca i64, align 8
  %14 = alloca i64, align 8
  %15 = alloca i32, align 4
  %16 = alloca i64, align 8
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  %19 = alloca i8, align 1
  %20 = alloca [65 x i8], align 16
  %21 = alloca i64, align 8
  store ptr %0, ptr %10, align 8
  call void @llvm.dbg.declare(metadata ptr %10, metadata !449, metadata !DIExpression()), !dbg !450
  store ptr %1, ptr %11, align 8
  call void @llvm.dbg.declare(metadata ptr %11, metadata !451, metadata !DIExpression()), !dbg !452
  store i8 %2, ptr %12, align 1
  call void @llvm.dbg.declare(metadata ptr %12, metadata !453, metadata !DIExpression()), !dbg !454
  store i64 %3, ptr %13, align 8
  call void @llvm.dbg.declare(metadata ptr %13, metadata !455, metadata !DIExpression()), !dbg !456
  store i64 %4, ptr %14, align 8
  call void @llvm.dbg.declare(metadata ptr %14, metadata !457, metadata !DIExpression()), !dbg !458
  store i32 %5, ptr %15, align 4
  call void @llvm.dbg.declare(metadata ptr %15, metadata !459, metadata !DIExpression()), !dbg !460
  store i64 %6, ptr %16, align 8
  call void @llvm.dbg.declare(metadata ptr %16, metadata !461, metadata !DIExpression()), !dbg !462
  store i32 %7, ptr %17, align 4
  call void @llvm.dbg.declare(metadata ptr %17, metadata !463, metadata !DIExpression()), !dbg !464
  store i32 %8, ptr %18, align 4
  call void @llvm.dbg.declare(metadata ptr %18, metadata !465, metadata !DIExpression()), !dbg !466
  call void @llvm.dbg.declare(metadata ptr %19, metadata !467, metadata !DIExpression()), !dbg !468
  call void @llvm.dbg.declare(metadata ptr %20, metadata !469, metadata !DIExpression()), !dbg !473
  call void @llvm.dbg.declare(metadata ptr %21, metadata !474, metadata !DIExpression()), !dbg !475
  %22 = load i64, ptr %13, align 8, !dbg !476
  %23 = load i32, ptr %15, align 4, !dbg !477
  %24 = icmp ne i32 %23, 0, !dbg !477
  br i1 %24, label %25, label %63, !dbg !479

25:                                               ; preds = %9
  %26 = load i64, ptr %16, align 8, !dbg !480
  %27 = icmp slt i64 %26, 0, !dbg !483
  br i1 %27, label %28, label %37, !dbg !484

28:                                               ; preds = %25
  store i8 45, ptr %19, align 1, !dbg !485
  %29 = load i64, ptr %16, align 8, !dbg !487
  %30 = sub nsw i64 0, %29, !dbg !488
  store i64 %30, ptr %16, align 8, !dbg !489
  %31 = load i64, ptr %13, align 8, !dbg !490
  %32 = icmp ugt i64 %31, 0, !dbg !492
  br i1 %32, label %33, label %36, !dbg !493

33:                                               ; preds = %28
  %34 = load i64, ptr %13, align 8, !dbg !494
  %35 = add i64 %34, -1, !dbg !494
  store i64 %35, ptr %13, align 8, !dbg !494
  br label %36, !dbg !496

36:                                               ; preds = %33, %28
  br label %62, !dbg !497

37:                                               ; preds = %25
  %38 = load i8, ptr %12, align 1, !dbg !498
  %39 = sext i8 %38 to i32, !dbg !498
  %40 = icmp eq i32 %39, 43, !dbg !500
  br i1 %40, label %41, label %48, !dbg !501

41:                                               ; preds = %37
  store i8 43, ptr %19, align 1, !dbg !502
  %42 = load i64, ptr %13, align 8, !dbg !504
  %43 = icmp ugt i64 %42, 0, !dbg !506
  br i1 %43, label %44, label %47, !dbg !507

44:                                               ; preds = %41
  %45 = load i64, ptr %13, align 8, !dbg !508
  %46 = add i64 %45, -1, !dbg !508
  store i64 %46, ptr %13, align 8, !dbg !508
  br label %47, !dbg !510

47:                                               ; preds = %44, %41
  br label %61, !dbg !511

48:                                               ; preds = %37
  %49 = load i8, ptr %12, align 1, !dbg !512
  %50 = sext i8 %49 to i32, !dbg !512
  %51 = icmp eq i32 %50, 32, !dbg !514
  br i1 %51, label %52, label %59, !dbg !515

52:                                               ; preds = %48
  store i8 32, ptr %19, align 1, !dbg !516
  %53 = load i64, ptr %13, align 8, !dbg !518
  %54 = icmp ugt i64 %53, 0, !dbg !520
  br i1 %54, label %55, label %58, !dbg !521

55:                                               ; preds = %52
  %56 = load i64, ptr %13, align 8, !dbg !522
  %57 = add i64 %56, -1, !dbg !522
  store i64 %57, ptr %13, align 8, !dbg !522
  br label %58, !dbg !524

58:                                               ; preds = %55, %52
  br label %60, !dbg !525

59:                                               ; preds = %48
  store i8 0, ptr %19, align 1, !dbg !526
  br label %60

60:                                               ; preds = %59, %58
  br label %61

61:                                               ; preds = %60, %47
  br label %62

62:                                               ; preds = %61, %36
  br label %64, !dbg !528

63:                                               ; preds = %9
  store i8 0, ptr %19, align 1, !dbg !529
  br label %64

64:                                               ; preds = %63, %62
  %65 = load i64, ptr %16, align 8, !dbg !531
  %66 = icmp eq i64 %65, 0, !dbg !533
  br i1 %66, label %67, label %70, !dbg !534

67:                                               ; preds = %64
  %68 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !535
  %69 = call ptr @strcpy(ptr noundef %68, ptr noundef @.str.2), !dbg !537
  br label %76, !dbg !538

70:                                               ; preds = %64
  %71 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !539
  %72 = load i64, ptr %16, align 8, !dbg !541
  %73 = load i32, ptr %17, align 4, !dbg !542
  %74 = load i32, ptr %18, align 4, !dbg !543
  %75 = call ptr @print_integer(ptr noundef %71, i64 noundef %72, i32 noundef %73, i32 noundef %74), !dbg !544
  br label %76

76:                                               ; preds = %70, %67
  %77 = load i64, ptr %14, align 8, !dbg !545
  %78 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !547
  %79 = call i64 @strlen(ptr noundef %78), !dbg !548
  %80 = icmp ult i64 %77, %79, !dbg !549
  br i1 %80, label %81, label %84, !dbg !550

81:                                               ; preds = %76
  %82 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !551
  %83 = call i64 @strlen(ptr noundef %82), !dbg !553
  store i64 %83, ptr %14, align 8, !dbg !554
  br label %84, !dbg !555

84:                                               ; preds = %81, %76
  %85 = load i64, ptr %13, align 8, !dbg !556
  %86 = load i64, ptr %14, align 8, !dbg !558
  %87 = icmp ult i64 %85, %86, !dbg !559
  br i1 %87, label %88, label %90, !dbg !560

88:                                               ; preds = %84
  %89 = load i64, ptr %14, align 8, !dbg !561
  store i64 %89, ptr %13, align 8, !dbg !563
  br label %90, !dbg !564

90:                                               ; preds = %88, %84
  %91 = load i8, ptr %12, align 1, !dbg !565
  %92 = sext i8 %91 to i32, !dbg !565
  %93 = icmp ne i32 %92, 45, !dbg !567
  br i1 %93, label %94, label %141, !dbg !568

94:                                               ; preds = %90
  %95 = load i8, ptr %12, align 1, !dbg !569
  %96 = sext i8 %95 to i32, !dbg !569
  %97 = icmp eq i32 %96, 48, !dbg !572
  br i1 %97, label %98, label %119, !dbg !573

98:                                               ; preds = %94
  store i64 0, ptr %21, align 8, !dbg !574
  br label %99, !dbg !577

99:                                               ; preds = %108, %98
  %100 = load i64, ptr %21, align 8, !dbg !578
  %101 = load i64, ptr %13, align 8, !dbg !580
  %102 = load i64, ptr %14, align 8, !dbg !581
  %103 = sub i64 %101, %102, !dbg !582
  %104 = icmp ult i64 %100, %103, !dbg !583
  br i1 %104, label %105, label %111, !dbg !584

105:                                              ; preds = %99
  %106 = load ptr, ptr %10, align 8, !dbg !585
  %107 = load ptr, ptr %11, align 8, !dbg !587
  call void @put_char(ptr noundef %106, ptr noundef %107, i8 noundef signext 48), !dbg !588
  br label %108, !dbg !589

108:                                              ; preds = %105
  %109 = load i64, ptr %21, align 8, !dbg !590
  %110 = add i64 %109, 1, !dbg !590
  store i64 %110, ptr %21, align 8, !dbg !590
  br label %99, !dbg !591, !llvm.loop !592

111:                                              ; preds = %99
  %112 = load i8, ptr %19, align 1, !dbg !594
  %113 = icmp ne i8 %112, 0, !dbg !594
  br i1 %113, label %114, label %118, !dbg !596

114:                                              ; preds = %111
  %115 = load ptr, ptr %10, align 8, !dbg !597
  %116 = load ptr, ptr %11, align 8, !dbg !599
  %117 = load i8, ptr %19, align 1, !dbg !600
  call void @put_char(ptr noundef %115, ptr noundef %116, i8 noundef signext %117), !dbg !601
  br label %118, !dbg !602

118:                                              ; preds = %114, %111
  br label %140, !dbg !603

119:                                              ; preds = %94
  %120 = load i8, ptr %19, align 1, !dbg !604
  %121 = icmp ne i8 %120, 0, !dbg !604
  br i1 %121, label %122, label %126, !dbg !607

122:                                              ; preds = %119
  %123 = load ptr, ptr %10, align 8, !dbg !608
  %124 = load ptr, ptr %11, align 8, !dbg !610
  %125 = load i8, ptr %19, align 1, !dbg !611
  call void @put_char(ptr noundef %123, ptr noundef %124, i8 noundef signext %125), !dbg !612
  br label %126, !dbg !613

126:                                              ; preds = %122, %119
  store i64 0, ptr %21, align 8, !dbg !614
  br label %127, !dbg !616

127:                                              ; preds = %136, %126
  %128 = load i64, ptr %21, align 8, !dbg !617
  %129 = load i64, ptr %13, align 8, !dbg !619
  %130 = load i64, ptr %14, align 8, !dbg !620
  %131 = sub i64 %129, %130, !dbg !621
  %132 = icmp ult i64 %128, %131, !dbg !622
  br i1 %132, label %133, label %139, !dbg !623

133:                                              ; preds = %127
  %134 = load ptr, ptr %10, align 8, !dbg !624
  %135 = load ptr, ptr %11, align 8, !dbg !626
  call void @put_char(ptr noundef %134, ptr noundef %135, i8 noundef signext 32), !dbg !627
  br label %136, !dbg !628

136:                                              ; preds = %133
  %137 = load i64, ptr %21, align 8, !dbg !629
  %138 = add i64 %137, 1, !dbg !629
  store i64 %138, ptr %21, align 8, !dbg !629
  br label %127, !dbg !630, !llvm.loop !631

139:                                              ; preds = %127
  br label %140

140:                                              ; preds = %139, %118
  br label %141, !dbg !633

141:                                              ; preds = %140, %90
  store i64 0, ptr %21, align 8, !dbg !634
  br label %142, !dbg !636

142:                                              ; preds = %160, %141
  %143 = load i64, ptr %21, align 8, !dbg !637
  %144 = load i64, ptr %14, align 8, !dbg !639
  %145 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !640
  %146 = call i64 @strlen(ptr noundef %145), !dbg !641
  %147 = sub i64 %144, %146, !dbg !642
  %148 = icmp ult i64 %143, %147, !dbg !643
  br i1 %148, label %149, label %163, !dbg !644

149:                                              ; preds = %142
  %150 = load i8, ptr %12, align 1, !dbg !645
  %151 = sext i8 %150 to i32, !dbg !645
  %152 = icmp eq i32 %151, 48, !dbg !648
  br i1 %152, label %153, label %156, !dbg !649

153:                                              ; preds = %149
  %154 = load ptr, ptr %10, align 8, !dbg !650
  %155 = load ptr, ptr %11, align 8, !dbg !652
  call void @put_char(ptr noundef %154, ptr noundef %155, i8 noundef signext 48), !dbg !653
  br label %159, !dbg !654

156:                                              ; preds = %149
  %157 = load ptr, ptr %10, align 8, !dbg !655
  %158 = load ptr, ptr %11, align 8, !dbg !657
  call void @put_char(ptr noundef %157, ptr noundef %158, i8 noundef signext 32), !dbg !658
  br label %159

159:                                              ; preds = %156, %153
  br label %160, !dbg !659

160:                                              ; preds = %159
  %161 = load i64, ptr %21, align 8, !dbg !660
  %162 = add i64 %161, 1, !dbg !660
  store i64 %162, ptr %21, align 8, !dbg !660
  br label %142, !dbg !661, !llvm.loop !662

163:                                              ; preds = %142
  store i64 0, ptr %21, align 8, !dbg !664
  br label %164, !dbg !666

164:                                              ; preds = %175, %163
  %165 = load i64, ptr %21, align 8, !dbg !667
  %166 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !669
  %167 = call i64 @strlen(ptr noundef %166), !dbg !670
  %168 = icmp ult i64 %165, %167, !dbg !671
  br i1 %168, label %169, label %178, !dbg !672

169:                                              ; preds = %164
  %170 = load ptr, ptr %10, align 8, !dbg !673
  %171 = load ptr, ptr %11, align 8, !dbg !675
  %172 = load i64, ptr %21, align 8, !dbg !676
  %173 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 %172, !dbg !677
  %174 = load i8, ptr %173, align 1, !dbg !677
  call void @put_char(ptr noundef %170, ptr noundef %171, i8 noundef signext %174), !dbg !678
  br label %175, !dbg !679

175:                                              ; preds = %169
  %176 = load i64, ptr %21, align 8, !dbg !680
  %177 = add i64 %176, 1, !dbg !680
  store i64 %177, ptr %21, align 8, !dbg !680
  br label %164, !dbg !681, !llvm.loop !682

178:                                              ; preds = %164
  %179 = load i8, ptr %12, align 1, !dbg !684
  %180 = sext i8 %179 to i32, !dbg !684
  %181 = icmp eq i32 %180, 45, !dbg !686
  br i1 %181, label %182, label %197, !dbg !687

182:                                              ; preds = %178
  store i64 0, ptr %21, align 8, !dbg !688
  br label %183, !dbg !691

183:                                              ; preds = %193, %182
  %184 = load i64, ptr %21, align 8, !dbg !692
  %185 = load i64, ptr %13, align 8, !dbg !694
  %186 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !695
  %187 = call i64 @strlen(ptr noundef %186), !dbg !696
  %188 = sub i64 %185, %187, !dbg !697
  %189 = icmp ult i64 %184, %188, !dbg !698
  br i1 %189, label %190, label %196, !dbg !699

190:                                              ; preds = %183
  %191 = load ptr, ptr %10, align 8, !dbg !700
  %192 = load ptr, ptr %11, align 8, !dbg !702
  call void @put_char(ptr noundef %191, ptr noundef %192, i8 noundef signext 32), !dbg !703
  br label %193, !dbg !704

193:                                              ; preds = %190
  %194 = load i64, ptr %21, align 8, !dbg !705
  %195 = add i64 %194, 1, !dbg !705
  store i64 %195, ptr %21, align 8, !dbg !705
  br label %183, !dbg !706, !llvm.loop !707

196:                                              ; preds = %183
  br label %197, !dbg !709

197:                                              ; preds = %196, %178
  ret void, !dbg !710
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_string(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i32 noundef %3, ptr noundef %4) #0 !dbg !711 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !714, metadata !DIExpression()), !dbg !715
  store ptr %1, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !716, metadata !DIExpression()), !dbg !717
  store i8 %2, ptr %8, align 1
  call void @llvm.dbg.declare(metadata ptr %8, metadata !718, metadata !DIExpression()), !dbg !719
  store i32 %3, ptr %9, align 4
  call void @llvm.dbg.declare(metadata ptr %9, metadata !720, metadata !DIExpression()), !dbg !721
  store ptr %4, ptr %10, align 8
  call void @llvm.dbg.declare(metadata ptr %10, metadata !722, metadata !DIExpression()), !dbg !723
  call void @llvm.dbg.declare(metadata ptr %11, metadata !724, metadata !DIExpression()), !dbg !725
  %14 = load i32, ptr %9, align 4, !dbg !726
  %15 = sext i32 %14 to i64, !dbg !726
  %16 = load ptr, ptr %10, align 8, !dbg !727
  %17 = call i64 @strlen(ptr noundef %16), !dbg !728
  %18 = sub i64 %15, %17, !dbg !729
  %19 = trunc i64 %18 to i32, !dbg !726
  store i32 %19, ptr %11, align 4, !dbg !725
  %20 = load i32, ptr %11, align 4, !dbg !730
  %21 = icmp slt i32 %20, 0, !dbg !732
  br i1 %21, label %22, label %23, !dbg !733

22:                                               ; preds = %5
  store i32 0, ptr %11, align 4, !dbg !734
  br label %23, !dbg !736

23:                                               ; preds = %22, %5
  %24 = load i8, ptr %8, align 1, !dbg !737
  %25 = sext i8 %24 to i32, !dbg !737
  %26 = icmp eq i32 %25, 43, !dbg !739
  br i1 %26, label %31, label %27, !dbg !740

27:                                               ; preds = %23
  %28 = load i8, ptr %8, align 1, !dbg !741
  %29 = sext i8 %28 to i32, !dbg !741
  %30 = icmp eq i32 %29, 0, !dbg !742
  br i1 %30, label %31, label %43, !dbg !743

31:                                               ; preds = %27, %23
  call void @llvm.dbg.declare(metadata ptr %12, metadata !744, metadata !DIExpression()), !dbg !747
  store i32 0, ptr %12, align 4, !dbg !747
  br label %32, !dbg !748

32:                                               ; preds = %39, %31
  %33 = load i32, ptr %12, align 4, !dbg !749
  %34 = load i32, ptr %11, align 4, !dbg !751
  %35 = icmp slt i32 %33, %34, !dbg !752
  br i1 %35, label %36, label %42, !dbg !753

36:                                               ; preds = %32
  %37 = load ptr, ptr %6, align 8, !dbg !754
  %38 = load ptr, ptr %7, align 8, !dbg !756
  call void @put_char(ptr noundef %37, ptr noundef %38, i8 noundef signext 32), !dbg !757
  br label %39, !dbg !758

39:                                               ; preds = %36
  %40 = load i32, ptr %12, align 4, !dbg !759
  %41 = add nsw i32 %40, 1, !dbg !759
  store i32 %41, ptr %12, align 4, !dbg !759
  br label %32, !dbg !760, !llvm.loop !761

42:                                               ; preds = %32
  br label %43, !dbg !763

43:                                               ; preds = %42, %27
  br label %44, !dbg !764

44:                                               ; preds = %54, %43
  %45 = load ptr, ptr %10, align 8, !dbg !765
  %46 = load i8, ptr %45, align 1, !dbg !768
  %47 = sext i8 %46 to i32, !dbg !768
  %48 = icmp ne i32 %47, 0, !dbg !769
  br i1 %48, label %49, label %57, !dbg !770

49:                                               ; preds = %44
  %50 = load ptr, ptr %6, align 8, !dbg !771
  %51 = load ptr, ptr %7, align 8, !dbg !773
  %52 = load ptr, ptr %10, align 8, !dbg !774
  %53 = load i8, ptr %52, align 1, !dbg !775
  call void @put_char(ptr noundef %50, ptr noundef %51, i8 noundef signext %53), !dbg !776
  br label %54, !dbg !777

54:                                               ; preds = %49
  %55 = load ptr, ptr %10, align 8, !dbg !778
  %56 = getelementptr inbounds i8, ptr %55, i32 1, !dbg !778
  store ptr %56, ptr %10, align 8, !dbg !778
  br label %44, !dbg !779, !llvm.loop !780

57:                                               ; preds = %44
  %58 = load i8, ptr %8, align 1, !dbg !782
  %59 = sext i8 %58 to i32, !dbg !782
  %60 = icmp eq i32 %59, 45, !dbg !784
  br i1 %60, label %61, label %73, !dbg !785

61:                                               ; preds = %57
  call void @llvm.dbg.declare(metadata ptr %13, metadata !786, metadata !DIExpression()), !dbg !789
  store i32 0, ptr %13, align 4, !dbg !789
  br label %62, !dbg !790

62:                                               ; preds = %69, %61
  %63 = load i32, ptr %13, align 4, !dbg !791
  %64 = load i32, ptr %11, align 4, !dbg !793
  %65 = icmp slt i32 %63, %64, !dbg !794
  br i1 %65, label %66, label %72, !dbg !795

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8, !dbg !796
  %68 = load ptr, ptr %7, align 8, !dbg !798
  call void @put_char(ptr noundef %67, ptr noundef %68, i8 noundef signext 32), !dbg !799
  br label %69, !dbg !800

69:                                               ; preds = %66
  %70 = load i32, ptr %13, align 4, !dbg !801
  %71 = add nsw i32 %70, 1, !dbg !801
  store i32 %71, ptr %13, align 4, !dbg !801
  br label %62, !dbg !802, !llvm.loop !803

72:                                               ; preds = %62
  br label %73, !dbg !805

73:                                               ; preds = %72, %57
  ret void, !dbg !806
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @strcpy(ptr noalias noundef %0, ptr noalias noundef %1) #0 !dbg !807 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !812, metadata !DIExpression()), !dbg !813
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !814, metadata !DIExpression()), !dbg !815
  call void @llvm.dbg.declare(metadata ptr %5, metadata !816, metadata !DIExpression()), !dbg !817
  %6 = load ptr, ptr %3, align 8, !dbg !818
  store ptr %6, ptr %5, align 8, !dbg !817
  br label %7, !dbg !819

7:                                                ; preds = %15, %2
  %8 = load ptr, ptr %4, align 8, !dbg !820
  %9 = load i8, ptr %8, align 1, !dbg !822
  %10 = load ptr, ptr %3, align 8, !dbg !823
  store i8 %9, ptr %10, align 1, !dbg !824
  %11 = load ptr, ptr %3, align 8, !dbg !825
  %12 = getelementptr inbounds i8, ptr %11, i32 1, !dbg !825
  store ptr %12, ptr %3, align 8, !dbg !825
  %13 = load ptr, ptr %4, align 8, !dbg !826
  %14 = getelementptr inbounds i8, ptr %13, i32 1, !dbg !826
  store ptr %14, ptr %4, align 8, !dbg !826
  br label %15, !dbg !827

15:                                               ; preds = %7
  %16 = load ptr, ptr %4, align 8, !dbg !828
  %17 = load i8, ptr %16, align 1, !dbg !829
  %18 = sext i8 %17 to i32, !dbg !829
  %19 = icmp ne i32 %18, 0, !dbg !830
  br i1 %19, label %7, label %20, !dbg !827, !llvm.loop !831

20:                                               ; preds = %15
  %21 = load ptr, ptr %5, align 8, !dbg !833
  ret ptr %21, !dbg !834
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @print_integer(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) #0 !dbg !19 {
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !835, metadata !DIExpression()), !dbg !836
  store i64 %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !837, metadata !DIExpression()), !dbg !838
  store i32 %2, ptr %7, align 4
  call void @llvm.dbg.declare(metadata ptr %7, metadata !839, metadata !DIExpression()), !dbg !840
  store i32 %3, ptr %8, align 4
  call void @llvm.dbg.declare(metadata ptr %8, metadata !841, metadata !DIExpression()), !dbg !842
  %9 = load i64, ptr %6, align 8, !dbg !843
  %10 = icmp ne i64 %9, 0, !dbg !845
  br i1 %10, label %11, label %41, !dbg !846

11:                                               ; preds = %4
  %12 = load ptr, ptr %5, align 8, !dbg !847
  %13 = load i64, ptr %6, align 8, !dbg !849
  %14 = load i32, ptr %7, align 4, !dbg !850
  %15 = zext i32 %14 to i64, !dbg !850
  %16 = udiv i64 %13, %15, !dbg !851
  %17 = load i32, ptr %7, align 4, !dbg !852
  %18 = load i32, ptr %8, align 4, !dbg !853
  %19 = call ptr @print_integer(ptr noundef %12, i64 noundef %16, i32 noundef %17, i32 noundef %18), !dbg !854
  store ptr %19, ptr %5, align 8, !dbg !855
  %20 = load i32, ptr %8, align 4, !dbg !856
  %21 = icmp ne i32 %20, 0, !dbg !856
  br i1 %21, label %22, label %31, !dbg !858

22:                                               ; preds = %11
  %23 = load i64, ptr %6, align 8, !dbg !859
  %24 = load i32, ptr %7, align 4, !dbg !861
  %25 = zext i32 %24 to i64, !dbg !861
  %26 = urem i64 %23, %25, !dbg !862
  %27 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT_UPPER, i64 0, i64 %26, !dbg !863
  %28 = load i8, ptr %27, align 1, !dbg !863
  %29 = load ptr, ptr %5, align 8, !dbg !864
  %30 = getelementptr inbounds i8, ptr %29, i32 1, !dbg !864
  store ptr %30, ptr %5, align 8, !dbg !864
  store i8 %28, ptr %29, align 1, !dbg !865
  br label %40, !dbg !866

31:                                               ; preds = %11
  %32 = load i64, ptr %6, align 8, !dbg !867
  %33 = load i32, ptr %7, align 4, !dbg !869
  %34 = zext i32 %33 to i64, !dbg !869
  %35 = urem i64 %32, %34, !dbg !870
  %36 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT, i64 0, i64 %35, !dbg !871
  %37 = load i8, ptr %36, align 1, !dbg !871
  %38 = load ptr, ptr %5, align 8, !dbg !872
  %39 = getelementptr inbounds i8, ptr %38, i32 1, !dbg !872
  store ptr %39, ptr %5, align 8, !dbg !872
  store i8 %37, ptr %38, align 1, !dbg !873
  br label %40

40:                                               ; preds = %31, %22
  br label %41, !dbg !874

41:                                               ; preds = %40, %4
  %42 = load ptr, ptr %5, align 8, !dbg !875
  store i8 0, ptr %42, align 1, !dbg !876
  %43 = load ptr, ptr %5, align 8, !dbg !877
  ret ptr %43, !dbg !878
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i64 @strlen(ptr noundef %0) #0 !dbg !879 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !882, metadata !DIExpression()), !dbg !883
  call void @llvm.dbg.declare(metadata ptr %3, metadata !884, metadata !DIExpression()), !dbg !885
  store i64 0, ptr %3, align 8, !dbg !886
  br label %4, !dbg !887

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8, !dbg !888
  %6 = load i8, ptr %5, align 1, !dbg !889
  %7 = sext i8 %6 to i32, !dbg !889
  %8 = icmp ne i32 %7, 0, !dbg !890
  br i1 %8, label %9, label %14, !dbg !887

9:                                                ; preds = %4
  %10 = load ptr, ptr %2, align 8, !dbg !891
  %11 = getelementptr inbounds i8, ptr %10, i32 1, !dbg !891
  store ptr %11, ptr %2, align 8, !dbg !891
  %12 = load i64, ptr %3, align 8, !dbg !893
  %13 = add i64 %12, 1, !dbg !893
  store i64 %13, ptr %3, align 8, !dbg !893
  br label %4, !dbg !887, !llvm.loop !894

14:                                               ; preds = %4
  %15 = load i64, ptr %3, align 8, !dbg !896
  ret i64 %15, !dbg !897
}

declare i64 @write(i32 noundef, ptr noundef, i64 noundef) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!26}
!llvm.module.flags = !{!40, !41, !42, !43, !44, !45, !46}
!llvm.ident = !{!47}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 357, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "printf_hello_world/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "a616719ef832c89a24961080dd491670")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 24, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 3)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 357, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 112, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 14)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(scope: null, file: !2, line: 103, type: !14, isLocal: true, isDefinition: true)
!14 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 16, elements: !15)
!15 = !{!16}
!16 = !DISubrange(count: 2)
!17 = !DIGlobalVariableExpression(var: !18, expr: !DIExpression())
!18 = distinct !DIGlobalVariable(name: "DIGIT", scope: !19, file: !2, line: 38, type: !35, isLocal: true, isDefinition: true)
!19 = distinct !DISubprogram(name: "print_integer", scope: !2, file: !2, line: 37, type: !20, scopeLine: 37, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!20 = !DISubroutineType(types: !21)
!21 = !{!22, !22, !23, !24, !25}
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!23 = !DIBasicType(name: "unsigned long long", size: 64, encoding: DW_ATE_unsigned)
!24 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !27, globals: !32, splitDebugInlining: false, nameTableKind: None)
!27 = !{!28, !4, !29, !30, !31, !23, !24}
!28 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!29 = !DIBasicType(name: "unsigned short", size: 16, encoding: DW_ATE_unsigned)
!30 = !DIBasicType(name: "short", size: 16, encoding: DW_ATE_signed)
!31 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!32 = !{!0, !7, !12, !17, !33}
!33 = !DIGlobalVariableExpression(var: !34, expr: !DIExpression())
!34 = distinct !DIGlobalVariable(name: "DIGIT_UPPER", scope: !19, file: !2, line: 39, type: !35, isLocal: true, isDefinition: true)
!35 = !DICompositeType(tag: DW_TAG_array_type, baseType: !36, size: 136, elements: !37)
!36 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!37 = !{!38}
!38 = !DISubrange(count: 17)
!39 = !{}
!40 = !{i32 7, !"Dwarf Version", i32 5}
!41 = !{i32 2, !"Debug Info Version", i32 3}
!42 = !{i32 1, !"wchar_size", i32 4}
!43 = !{i32 8, !"PIC Level", i32 2}
!44 = !{i32 7, !"PIE Level", i32 2}
!45 = !{i32 7, !"uwtable", i32 2}
!46 = !{i32 7, !"frame-pointer", i32 2}
!47 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!48 = distinct !DISubprogram(name: "printf", scope: !2, file: !2, line: 343, type: !49, scopeLine: 343, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!49 = !DISubroutineType(types: !50)
!50 = !{!25, !51, null}
!51 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !36, size: 64)
!52 = !DILocalVariable(name: "fmt", arg: 1, scope: !48, file: !2, line: 343, type: !51)
!53 = !DILocation(line: 343, column: 24, scope: !48)
!54 = !DILocalVariable(name: "args", scope: !48, file: !2, line: 344, type: !55)
!55 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !56, line: 12, baseType: !57)
!56 = !DIFile(filename: "./include/__stdarg_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "7bd78a282b99fcfe41a9e3c566d14f7d")
!57 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !2, baseType: !58)
!58 = !DICompositeType(tag: DW_TAG_array_type, baseType: !59, size: 192, elements: !65)
!59 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !60)
!60 = !{!61, !62, !63, !64}
!61 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !59, file: !2, line: 344, baseType: !24, size: 32)
!62 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !59, file: !2, line: 344, baseType: !24, size: 32, offset: 32)
!63 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !59, file: !2, line: 344, baseType: !28, size: 64, offset: 64)
!64 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !59, file: !2, line: 344, baseType: !28, size: 64, offset: 128)
!65 = !{!66}
!66 = !DISubrange(count: 1)
!67 = !DILocation(line: 344, column: 10, scope: !48)
!68 = !DILocation(line: 346, column: 2, scope: !48)
!69 = !DILocation(line: 348, column: 25, scope: !48)
!70 = !DILocation(line: 348, column: 30, scope: !48)
!71 = !DILocation(line: 348, column: 2, scope: !48)
!72 = !DILocation(line: 350, column: 2, scope: !48)
!73 = !DILocation(line: 352, column: 2, scope: !48)
!74 = distinct !DISubprogram(name: "do_vprintf", scope: !2, file: !2, line: 183, type: !75, scopeLine: 184, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!75 = !DISubroutineType(types: !76)
!76 = !{!25, !77, !28, !51, !80}
!77 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !78, size: 64)
!78 = !DISubroutineType(types: !79)
!79 = !{null, !28, !4}
!80 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !59, size: 64)
!81 = !DILocalVariable(name: "func", arg: 1, scope: !74, file: !2, line: 183, type: !77)
!82 = !DILocation(line: 183, column: 19, scope: !74)
!83 = !DILocalVariable(name: "state", arg: 2, scope: !74, file: !2, line: 183, type: !28)
!84 = !DILocation(line: 183, column: 53, scope: !74)
!85 = !DILocalVariable(name: "fmt", arg: 3, scope: !74, file: !2, line: 183, type: !51)
!86 = !DILocation(line: 183, column: 72, scope: !74)
!87 = !DILocalVariable(name: "args", arg: 4, scope: !74, file: !2, line: 183, type: !80)
!88 = !DILocation(line: 183, column: 85, scope: !74)
!89 = !DILocalVariable(name: "flag", scope: !74, file: !2, line: 185, type: !4)
!90 = !DILocation(line: 185, column: 7, scope: !74)
!91 = !DILocalVariable(name: "width", scope: !74, file: !2, line: 186, type: !25)
!92 = !DILocation(line: 186, column: 6, scope: !74)
!93 = !DILocalVariable(name: "precision", scope: !74, file: !2, line: 187, type: !25)
!94 = !DILocation(line: 187, column: 6, scope: !74)
!95 = !DILocalVariable(name: "modifier", scope: !74, file: !2, line: 188, type: !4)
!96 = !DILocation(line: 188, column: 7, scope: !74)
!97 = !DILocalVariable(name: "val", scope: !74, file: !2, line: 189, type: !98)
!98 = !DIBasicType(name: "long long", size: 64, encoding: DW_ATE_signed)
!99 = !DILocation(line: 189, column: 12, scope: !74)
!100 = !DILocalVariable(name: "p", scope: !74, file: !2, line: 190, type: !51)
!101 = !DILocation(line: 190, column: 14, scope: !74)
!102 = !DILocation(line: 192, column: 2, scope: !74)
!103 = !DILocation(line: 192, column: 11, scope: !104)
!104 = distinct !DILexicalBlock(scope: !105, file: !2, line: 192, column: 2)
!105 = distinct !DILexicalBlock(scope: !74, file: !2, line: 192, column: 2)
!106 = !DILocation(line: 192, column: 10, scope: !104)
!107 = !DILocation(line: 192, column: 15, scope: !104)
!108 = !DILocation(line: 192, column: 2, scope: !105)
!109 = !DILocation(line: 193, column: 8, scope: !110)
!110 = distinct !DILexicalBlock(scope: !111, file: !2, line: 193, column: 7)
!111 = distinct !DILexicalBlock(scope: !104, file: !2, line: 192, column: 31)
!112 = !DILocation(line: 193, column: 7, scope: !110)
!113 = !DILocation(line: 193, column: 12, scope: !110)
!114 = !DILocation(line: 193, column: 7, scope: !111)
!115 = !DILocation(line: 194, column: 13, scope: !116)
!116 = distinct !DILexicalBlock(scope: !110, file: !2, line: 193, column: 20)
!117 = !DILocation(line: 194, column: 19, scope: !116)
!118 = !DILocation(line: 194, column: 27, scope: !116)
!119 = !DILocation(line: 194, column: 26, scope: !116)
!120 = !DILocation(line: 194, column: 4, scope: !116)
!121 = !DILocation(line: 196, column: 3, scope: !116)
!122 = !DILocation(line: 198, column: 7, scope: !123)
!123 = distinct !DILexicalBlock(scope: !110, file: !2, line: 196, column: 10)
!124 = !DILocation(line: 201, column: 13, scope: !123)
!125 = !DILocation(line: 201, column: 12, scope: !123)
!126 = !DILocation(line: 201, column: 4, scope: !123)
!127 = !DILocation(line: 206, column: 13, scope: !128)
!128 = distinct !DILexicalBlock(scope: !123, file: !2, line: 201, column: 18)
!129 = !DILocation(line: 206, column: 12, scope: !128)
!130 = !DILocation(line: 206, column: 10, scope: !128)
!131 = !DILocation(line: 207, column: 8, scope: !128)
!132 = !DILocation(line: 208, column: 5, scope: !128)
!133 = !DILocation(line: 210, column: 10, scope: !128)
!134 = !DILocation(line: 211, column: 5, scope: !128)
!135 = !DILocation(line: 215, column: 16, scope: !136)
!136 = distinct !DILexicalBlock(scope: !123, file: !2, line: 215, column: 8)
!137 = !DILocation(line: 215, column: 15, scope: !136)
!138 = !DILocation(line: 215, column: 12, scope: !136)
!139 = !DILocation(line: 215, column: 20, scope: !136)
!140 = !DILocation(line: 215, column: 24, scope: !136)
!141 = !DILocation(line: 215, column: 23, scope: !136)
!142 = !DILocation(line: 215, column: 28, scope: !136)
!143 = !DILocation(line: 215, column: 8, scope: !123)
!144 = !DILocation(line: 216, column: 11, scope: !145)
!145 = distinct !DILexicalBlock(scope: !136, file: !2, line: 215, column: 36)
!146 = !DILocation(line: 217, column: 5, scope: !145)
!147 = !DILocation(line: 217, column: 20, scope: !145)
!148 = !DILocation(line: 217, column: 19, scope: !145)
!149 = !DILocation(line: 217, column: 16, scope: !145)
!150 = !DILocation(line: 217, column: 24, scope: !145)
!151 = !DILocation(line: 217, column: 28, scope: !145)
!152 = !DILocation(line: 217, column: 27, scope: !145)
!153 = !DILocation(line: 217, column: 32, scope: !145)
!154 = !DILocation(line: 0, scope: !145)
!155 = !DILocation(line: 218, column: 12, scope: !156)
!156 = distinct !DILexicalBlock(scope: !145, file: !2, line: 217, column: 40)
!157 = !DILocation(line: 219, column: 16, scope: !156)
!158 = !DILocation(line: 219, column: 15, scope: !156)
!159 = !DILocation(line: 219, column: 20, scope: !156)
!160 = !DILocation(line: 219, column: 12, scope: !156)
!161 = !DILocation(line: 220, column: 9, scope: !156)
!162 = distinct !{!162, !146, !163, !164}
!163 = !DILocation(line: 221, column: 5, scope: !145)
!164 = !{!"llvm.loop.mustprogress"}
!165 = !DILocation(line: 223, column: 4, scope: !145)
!166 = !DILocation(line: 224, column: 11, scope: !167)
!167 = distinct !DILexicalBlock(scope: !136, file: !2, line: 223, column: 11)
!168 = !DILocation(line: 228, column: 9, scope: !169)
!169 = distinct !DILexicalBlock(scope: !123, file: !2, line: 228, column: 8)
!170 = !DILocation(line: 228, column: 8, scope: !169)
!171 = !DILocation(line: 228, column: 13, scope: !169)
!172 = !DILocation(line: 228, column: 8, scope: !123)
!173 = !DILocation(line: 229, column: 8, scope: !174)
!174 = distinct !DILexicalBlock(scope: !169, file: !2, line: 228, column: 21)
!175 = !DILocation(line: 230, column: 15, scope: !174)
!176 = !DILocation(line: 231, column: 5, scope: !174)
!177 = !DILocation(line: 231, column: 20, scope: !174)
!178 = !DILocation(line: 231, column: 19, scope: !174)
!179 = !DILocation(line: 231, column: 16, scope: !174)
!180 = !DILocation(line: 231, column: 24, scope: !174)
!181 = !DILocation(line: 231, column: 28, scope: !174)
!182 = !DILocation(line: 231, column: 27, scope: !174)
!183 = !DILocation(line: 231, column: 32, scope: !174)
!184 = !DILocation(line: 0, scope: !174)
!185 = !DILocation(line: 232, column: 16, scope: !186)
!186 = distinct !DILexicalBlock(scope: !174, file: !2, line: 231, column: 40)
!187 = !DILocation(line: 233, column: 20, scope: !186)
!188 = !DILocation(line: 233, column: 19, scope: !186)
!189 = !DILocation(line: 233, column: 24, scope: !186)
!190 = !DILocation(line: 233, column: 16, scope: !186)
!191 = !DILocation(line: 234, column: 9, scope: !186)
!192 = distinct !{!192, !176, !193, !164}
!193 = !DILocation(line: 235, column: 5, scope: !174)
!194 = !DILocation(line: 237, column: 4, scope: !174)
!195 = !DILocation(line: 238, column: 15, scope: !196)
!196 = distinct !DILexicalBlock(scope: !169, file: !2, line: 237, column: 11)
!197 = !DILocation(line: 242, column: 13, scope: !123)
!198 = !DILocation(line: 242, column: 12, scope: !123)
!199 = !DILocation(line: 242, column: 4, scope: !123)
!200 = !DILocation(line: 244, column: 14, scope: !201)
!201 = distinct !DILexicalBlock(scope: !123, file: !2, line: 242, column: 18)
!202 = !DILocation(line: 245, column: 8, scope: !201)
!203 = !DILocation(line: 246, column: 5, scope: !201)
!204 = !DILocation(line: 249, column: 14, scope: !201)
!205 = !DILocation(line: 250, column: 8, scope: !201)
!206 = !DILocation(line: 251, column: 10, scope: !207)
!207 = distinct !DILexicalBlock(scope: !201, file: !2, line: 251, column: 9)
!208 = !DILocation(line: 251, column: 9, scope: !207)
!209 = !DILocation(line: 251, column: 14, scope: !207)
!210 = !DILocation(line: 251, column: 9, scope: !201)
!211 = !DILocation(line: 252, column: 15, scope: !212)
!212 = distinct !DILexicalBlock(scope: !207, file: !2, line: 251, column: 22)
!213 = !DILocation(line: 253, column: 9, scope: !212)
!214 = !DILocation(line: 254, column: 5, scope: !212)
!215 = !DILocation(line: 255, column: 5, scope: !201)
!216 = !DILocation(line: 257, column: 14, scope: !201)
!217 = !DILocation(line: 258, column: 5, scope: !201)
!218 = !DILocation(line: 261, column: 13, scope: !123)
!219 = !DILocation(line: 261, column: 12, scope: !123)
!220 = !DILocation(line: 261, column: 4, scope: !123)
!221 = !DILocation(line: 263, column: 14, scope: !222)
!222 = distinct !DILexicalBlock(scope: !123, file: !2, line: 261, column: 18)
!223 = !DILocation(line: 263, column: 20, scope: !222)
!224 = !DILocation(line: 263, column: 5, scope: !222)
!225 = !DILocation(line: 264, column: 5, scope: !222)
!226 = !DILocation(line: 266, column: 14, scope: !222)
!227 = !DILocation(line: 266, column: 20, scope: !222)
!228 = !DILocation(line: 266, column: 34, scope: !222)
!229 = !DILocation(line: 266, column: 27, scope: !222)
!230 = !DILocation(line: 266, column: 5, scope: !222)
!231 = !DILocation(line: 267, column: 5, scope: !222)
!232 = !DILocation(line: 269, column: 9, scope: !233)
!233 = distinct !DILexicalBlock(scope: !222, file: !2, line: 269, column: 9)
!234 = !DILocation(line: 269, column: 18, scope: !233)
!235 = !DILocation(line: 269, column: 9, scope: !222)
!236 = !DILocation(line: 270, column: 12, scope: !237)
!237 = distinct !DILexicalBlock(scope: !233, file: !2, line: 269, column: 26)
!238 = !DILocation(line: 270, column: 10, scope: !237)
!239 = !DILocation(line: 271, column: 5, scope: !237)
!240 = !DILocation(line: 271, column: 16, scope: !241)
!241 = distinct !DILexicalBlock(scope: !233, file: !2, line: 271, column: 16)
!242 = !DILocation(line: 271, column: 25, scope: !241)
!243 = !DILocation(line: 271, column: 16, scope: !233)
!244 = !DILocation(line: 272, column: 12, scope: !245)
!245 = distinct !DILexicalBlock(scope: !241, file: !2, line: 271, column: 33)
!246 = !DILocation(line: 272, column: 10, scope: !245)
!247 = !DILocation(line: 273, column: 5, scope: !245)
!248 = !DILocation(line: 273, column: 16, scope: !249)
!249 = distinct !DILexicalBlock(scope: !241, file: !2, line: 273, column: 16)
!250 = !DILocation(line: 273, column: 25, scope: !249)
!251 = !DILocation(line: 273, column: 16, scope: !241)
!252 = !DILocation(line: 274, column: 29, scope: !253)
!253 = distinct !DILexicalBlock(scope: !249, file: !2, line: 273, column: 33)
!254 = !DILocation(line: 274, column: 12, scope: !253)
!255 = !DILocation(line: 274, column: 10, scope: !253)
!256 = !DILocation(line: 275, column: 5, scope: !253)
!257 = !DILocation(line: 276, column: 12, scope: !258)
!258 = distinct !DILexicalBlock(scope: !249, file: !2, line: 275, column: 12)
!259 = !DILocation(line: 276, column: 10, scope: !258)
!260 = !DILocation(line: 278, column: 28, scope: !222)
!261 = !DILocation(line: 278, column: 34, scope: !222)
!262 = !DILocation(line: 278, column: 41, scope: !222)
!263 = !DILocation(line: 278, column: 47, scope: !222)
!264 = !DILocation(line: 278, column: 54, scope: !222)
!265 = !DILocation(line: 278, column: 68, scope: !222)
!266 = !DILocation(line: 278, column: 5, scope: !222)
!267 = !DILocation(line: 279, column: 5, scope: !222)
!268 = !DILocation(line: 281, column: 9, scope: !269)
!269 = distinct !DILexicalBlock(scope: !222, file: !2, line: 281, column: 9)
!270 = !DILocation(line: 281, column: 18, scope: !269)
!271 = !DILocation(line: 281, column: 9, scope: !222)
!272 = !DILocation(line: 282, column: 12, scope: !273)
!273 = distinct !DILexicalBlock(scope: !269, file: !2, line: 281, column: 26)
!274 = !DILocation(line: 282, column: 10, scope: !273)
!275 = !DILocation(line: 283, column: 5, scope: !273)
!276 = !DILocation(line: 283, column: 16, scope: !277)
!277 = distinct !DILexicalBlock(scope: !269, file: !2, line: 283, column: 16)
!278 = !DILocation(line: 283, column: 25, scope: !277)
!279 = !DILocation(line: 283, column: 16, scope: !269)
!280 = !DILocation(line: 284, column: 12, scope: !281)
!281 = distinct !DILexicalBlock(scope: !277, file: !2, line: 283, column: 33)
!282 = !DILocation(line: 284, column: 10, scope: !281)
!283 = !DILocation(line: 285, column: 5, scope: !281)
!284 = !DILocation(line: 285, column: 16, scope: !285)
!285 = distinct !DILexicalBlock(scope: !277, file: !2, line: 285, column: 16)
!286 = !DILocation(line: 285, column: 25, scope: !285)
!287 = !DILocation(line: 285, column: 16, scope: !277)
!288 = !DILocation(line: 286, column: 29, scope: !289)
!289 = distinct !DILexicalBlock(scope: !285, file: !2, line: 285, column: 33)
!290 = !DILocation(line: 286, column: 12, scope: !289)
!291 = !DILocation(line: 286, column: 10, scope: !289)
!292 = !DILocation(line: 287, column: 5, scope: !289)
!293 = !DILocation(line: 288, column: 12, scope: !294)
!294 = distinct !DILexicalBlock(scope: !285, file: !2, line: 287, column: 12)
!295 = !DILocation(line: 288, column: 10, scope: !294)
!296 = !DILocation(line: 290, column: 28, scope: !222)
!297 = !DILocation(line: 290, column: 34, scope: !222)
!298 = !DILocation(line: 290, column: 41, scope: !222)
!299 = !DILocation(line: 290, column: 47, scope: !222)
!300 = !DILocation(line: 290, column: 54, scope: !222)
!301 = !DILocation(line: 290, column: 68, scope: !222)
!302 = !DILocation(line: 290, column: 5, scope: !222)
!303 = !DILocation(line: 291, column: 5, scope: !222)
!304 = !DILocation(line: 294, column: 9, scope: !305)
!305 = distinct !DILexicalBlock(scope: !222, file: !2, line: 294, column: 9)
!306 = !DILocation(line: 294, column: 18, scope: !305)
!307 = !DILocation(line: 294, column: 9, scope: !222)
!308 = !DILocation(line: 295, column: 12, scope: !309)
!309 = distinct !DILexicalBlock(scope: !305, file: !2, line: 294, column: 26)
!310 = !DILocation(line: 295, column: 10, scope: !309)
!311 = !DILocation(line: 296, column: 5, scope: !309)
!312 = !DILocation(line: 296, column: 16, scope: !313)
!313 = distinct !DILexicalBlock(scope: !305, file: !2, line: 296, column: 16)
!314 = !DILocation(line: 296, column: 25, scope: !313)
!315 = !DILocation(line: 296, column: 16, scope: !305)
!316 = !DILocation(line: 297, column: 12, scope: !317)
!317 = distinct !DILexicalBlock(scope: !313, file: !2, line: 296, column: 33)
!318 = !DILocation(line: 297, column: 10, scope: !317)
!319 = !DILocation(line: 298, column: 5, scope: !317)
!320 = !DILocation(line: 298, column: 16, scope: !321)
!321 = distinct !DILexicalBlock(scope: !313, file: !2, line: 298, column: 16)
!322 = !DILocation(line: 298, column: 25, scope: !321)
!323 = !DILocation(line: 298, column: 16, scope: !313)
!324 = !DILocation(line: 299, column: 29, scope: !325)
!325 = distinct !DILexicalBlock(scope: !321, file: !2, line: 298, column: 33)
!326 = !DILocation(line: 299, column: 12, scope: !325)
!327 = !DILocation(line: 299, column: 10, scope: !325)
!328 = !DILocation(line: 300, column: 5, scope: !325)
!329 = !DILocation(line: 301, column: 12, scope: !330)
!330 = distinct !DILexicalBlock(scope: !321, file: !2, line: 300, column: 12)
!331 = !DILocation(line: 301, column: 10, scope: !330)
!332 = !DILocation(line: 303, column: 28, scope: !222)
!333 = !DILocation(line: 303, column: 34, scope: !222)
!334 = !DILocation(line: 303, column: 41, scope: !222)
!335 = !DILocation(line: 303, column: 47, scope: !222)
!336 = !DILocation(line: 303, column: 54, scope: !222)
!337 = !DILocation(line: 303, column: 68, scope: !222)
!338 = !DILocation(line: 303, column: 78, scope: !222)
!339 = !DILocation(line: 303, column: 77, scope: !222)
!340 = !DILocation(line: 303, column: 82, scope: !222)
!341 = !DILocation(line: 303, column: 5, scope: !222)
!342 = !DILocation(line: 304, column: 5, scope: !222)
!343 = !DILocation(line: 307, column: 9, scope: !344)
!344 = distinct !DILexicalBlock(scope: !222, file: !2, line: 307, column: 9)
!345 = !DILocation(line: 307, column: 18, scope: !344)
!346 = !DILocation(line: 307, column: 9, scope: !222)
!347 = !DILocation(line: 308, column: 12, scope: !348)
!348 = distinct !DILexicalBlock(scope: !344, file: !2, line: 307, column: 26)
!349 = !DILocation(line: 308, column: 10, scope: !348)
!350 = !DILocation(line: 309, column: 5, scope: !348)
!351 = !DILocation(line: 309, column: 16, scope: !352)
!352 = distinct !DILexicalBlock(scope: !344, file: !2, line: 309, column: 16)
!353 = !DILocation(line: 309, column: 25, scope: !352)
!354 = !DILocation(line: 309, column: 16, scope: !344)
!355 = !DILocation(line: 310, column: 12, scope: !356)
!356 = distinct !DILexicalBlock(scope: !352, file: !2, line: 309, column: 33)
!357 = !DILocation(line: 310, column: 10, scope: !356)
!358 = !DILocation(line: 311, column: 5, scope: !356)
!359 = !DILocation(line: 311, column: 16, scope: !360)
!360 = distinct !DILexicalBlock(scope: !352, file: !2, line: 311, column: 16)
!361 = !DILocation(line: 311, column: 25, scope: !360)
!362 = !DILocation(line: 311, column: 16, scope: !352)
!363 = !DILocation(line: 312, column: 24, scope: !364)
!364 = distinct !DILexicalBlock(scope: !360, file: !2, line: 311, column: 33)
!365 = !DILocation(line: 312, column: 12, scope: !364)
!366 = !DILocation(line: 312, column: 10, scope: !364)
!367 = !DILocation(line: 313, column: 5, scope: !364)
!368 = !DILocation(line: 314, column: 12, scope: !369)
!369 = distinct !DILexicalBlock(scope: !360, file: !2, line: 313, column: 12)
!370 = !DILocation(line: 314, column: 10, scope: !369)
!371 = !DILocation(line: 316, column: 28, scope: !222)
!372 = !DILocation(line: 316, column: 34, scope: !222)
!373 = !DILocation(line: 316, column: 41, scope: !222)
!374 = !DILocation(line: 316, column: 47, scope: !222)
!375 = !DILocation(line: 316, column: 54, scope: !222)
!376 = !DILocation(line: 316, column: 68, scope: !222)
!377 = !DILocation(line: 316, column: 5, scope: !222)
!378 = !DILocation(line: 317, column: 5, scope: !222)
!379 = !DILocation(line: 319, column: 9, scope: !222)
!380 = !DILocation(line: 319, column: 7, scope: !222)
!381 = !DILocation(line: 320, column: 28, scope: !222)
!382 = !DILocation(line: 320, column: 34, scope: !222)
!383 = !DILocation(line: 320, column: 46, scope: !222)
!384 = !DILocation(line: 320, column: 90, scope: !222)
!385 = !DILocation(line: 320, column: 74, scope: !222)
!386 = !DILocation(line: 320, column: 5, scope: !222)
!387 = !DILocation(line: 321, column: 5, scope: !222)
!388 = !DILocation(line: 323, column: 9, scope: !222)
!389 = !DILocation(line: 323, column: 7, scope: !222)
!390 = !DILocation(line: 324, column: 27, scope: !222)
!391 = !DILocation(line: 324, column: 33, scope: !222)
!392 = !DILocation(line: 324, column: 40, scope: !222)
!393 = !DILocation(line: 324, column: 46, scope: !222)
!394 = !DILocation(line: 324, column: 53, scope: !222)
!395 = !DILocation(line: 324, column: 5, scope: !222)
!396 = !DILocation(line: 325, column: 5, scope: !222)
!397 = !DILocation(line: 327, column: 14, scope: !222)
!398 = !DILocation(line: 327, column: 20, scope: !222)
!399 = !DILocation(line: 327, column: 5, scope: !222)
!400 = !DILocation(line: 328, column: 14, scope: !222)
!401 = !DILocation(line: 328, column: 20, scope: !222)
!402 = !DILocation(line: 328, column: 28, scope: !222)
!403 = !DILocation(line: 328, column: 27, scope: !222)
!404 = !DILocation(line: 328, column: 5, scope: !222)
!405 = !DILocation(line: 329, column: 5, scope: !222)
!406 = !DILocation(line: 331, column: 11, scope: !123)
!407 = !DILocation(line: 333, column: 2, scope: !111)
!408 = !DILocation(line: 192, column: 27, scope: !104)
!409 = !DILocation(line: 192, column: 2, scope: !104)
!410 = distinct !{!410, !108, !411, !164}
!411 = !DILocation(line: 333, column: 2, scope: !105)
!412 = !DILocation(line: 335, column: 2, scope: !74)
!413 = distinct !DISubprogram(name: "sout", scope: !2, file: !2, line: 339, type: !78, scopeLine: 339, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!414 = !DILocalVariable(name: "state", arg: 1, scope: !413, file: !2, line: 339, type: !28)
!415 = !DILocation(line: 339, column: 24, scope: !413)
!416 = !DILocalVariable(name: "c", arg: 2, scope: !413, file: !2, line: 339, type: !4)
!417 = !DILocation(line: 339, column: 36, scope: !413)
!418 = !DILocation(line: 340, column: 2, scope: !413)
!419 = !DILocation(line: 341, column: 1, scope: !413)
!420 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 355, type: !421, scopeLine: 356, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!421 = !DISubroutineType(types: !422)
!422 = !{!25, !25, !423}
!423 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!424 = !DILocalVariable(name: "argc", arg: 1, scope: !420, file: !2, line: 355, type: !25)
!425 = !DILocation(line: 355, column: 15, scope: !420)
!426 = !DILocalVariable(name: "argv", arg: 2, scope: !420, file: !2, line: 355, type: !423)
!427 = !DILocation(line: 355, column: 27, scope: !420)
!428 = !DILocation(line: 357, column: 2, scope: !420)
!429 = !DILocation(line: 358, column: 2, scope: !420)
!430 = distinct !DISubprogram(name: "put_char", scope: !2, file: !2, line: 54, type: !431, scopeLine: 54, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!431 = !DISubroutineType(types: !432)
!432 = !{null, !77, !28, !4}
!433 = !DILocalVariable(name: "out", arg: 1, scope: !430, file: !2, line: 54, type: !77)
!434 = !DILocation(line: 54, column: 29, scope: !430)
!435 = !DILocalVariable(name: "state", arg: 2, scope: !430, file: !2, line: 54, type: !28)
!436 = !DILocation(line: 54, column: 62, scope: !430)
!437 = !DILocalVariable(name: "c", arg: 3, scope: !430, file: !2, line: 54, type: !4)
!438 = !DILocation(line: 54, column: 74, scope: !430)
!439 = !DILocation(line: 55, column: 4, scope: !430)
!440 = !DILocation(line: 55, column: 9, scope: !430)
!441 = !DILocation(line: 55, column: 16, scope: !430)
!442 = !DILocation(line: 55, column: 2, scope: !430)
!443 = !DILocation(line: 56, column: 1, scope: !430)
!444 = distinct !DISubprogram(name: "print_formated_integer", scope: !2, file: !2, line: 58, type: !445, scopeLine: 69, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!445 = !DISubroutineType(types: !446)
!446 = !{null, !77, !28, !4, !447, !447, !25, !98, !25, !25}
!447 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !448, line: 18, baseType: !31)
!448 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!449 = !DILocalVariable(name: "out", arg: 1, scope: !444, file: !2, line: 59, type: !77)
!450 = !DILocation(line: 59, column: 9, scope: !444)
!451 = !DILocalVariable(name: "state", arg: 2, scope: !444, file: !2, line: 60, type: !28)
!452 = !DILocation(line: 60, column: 8, scope: !444)
!453 = !DILocalVariable(name: "flag", arg: 3, scope: !444, file: !2, line: 61, type: !4)
!454 = !DILocation(line: 61, column: 7, scope: !444)
!455 = !DILocalVariable(name: "width", arg: 4, scope: !444, file: !2, line: 62, type: !447)
!456 = !DILocation(line: 62, column: 9, scope: !444)
!457 = !DILocalVariable(name: "precision", arg: 5, scope: !444, file: !2, line: 63, type: !447)
!458 = !DILocation(line: 63, column: 9, scope: !444)
!459 = !DILocalVariable(name: "sign", arg: 6, scope: !444, file: !2, line: 64, type: !25)
!460 = !DILocation(line: 64, column: 6, scope: !444)
!461 = !DILocalVariable(name: "val", arg: 7, scope: !444, file: !2, line: 65, type: !98)
!462 = !DILocation(line: 65, column: 12, scope: !444)
!463 = !DILocalVariable(name: "base", arg: 8, scope: !444, file: !2, line: 66, type: !25)
!464 = !DILocation(line: 66, column: 6, scope: !444)
!465 = !DILocalVariable(name: "uppercasedigits", arg: 9, scope: !444, file: !2, line: 67, type: !25)
!466 = !DILocation(line: 67, column: 6, scope: !444)
!467 = !DILocalVariable(name: "extra", scope: !444, file: !2, line: 70, type: !4)
!468 = !DILocation(line: 70, column: 7, scope: !444)
!469 = !DILocalVariable(name: "buf", scope: !444, file: !2, line: 71, type: !470)
!470 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 520, elements: !471)
!471 = !{!472}
!472 = !DISubrange(count: 65)
!473 = !DILocation(line: 71, column: 7, scope: !444)
!474 = !DILocalVariable(name: "i", scope: !444, file: !2, line: 72, type: !447)
!475 = !DILocation(line: 72, column: 9, scope: !444)
!476 = !DILocation(line: 74, column: 9, scope: !444)
!477 = !DILocation(line: 77, column: 6, scope: !478)
!478 = distinct !DILexicalBlock(scope: !444, file: !2, line: 77, column: 6)
!479 = !DILocation(line: 77, column: 6, scope: !444)
!480 = !DILocation(line: 78, column: 7, scope: !481)
!481 = distinct !DILexicalBlock(scope: !482, file: !2, line: 78, column: 7)
!482 = distinct !DILexicalBlock(scope: !478, file: !2, line: 77, column: 12)
!483 = !DILocation(line: 78, column: 11, scope: !481)
!484 = !DILocation(line: 78, column: 7, scope: !482)
!485 = !DILocation(line: 79, column: 10, scope: !486)
!486 = distinct !DILexicalBlock(scope: !481, file: !2, line: 78, column: 16)
!487 = !DILocation(line: 80, column: 11, scope: !486)
!488 = !DILocation(line: 80, column: 10, scope: !486)
!489 = !DILocation(line: 80, column: 8, scope: !486)
!490 = !DILocation(line: 81, column: 8, scope: !491)
!491 = distinct !DILexicalBlock(scope: !486, file: !2, line: 81, column: 8)
!492 = !DILocation(line: 81, column: 14, scope: !491)
!493 = !DILocation(line: 81, column: 8, scope: !486)
!494 = !DILocation(line: 82, column: 10, scope: !495)
!495 = distinct !DILexicalBlock(scope: !491, file: !2, line: 81, column: 19)
!496 = !DILocation(line: 83, column: 4, scope: !495)
!497 = !DILocation(line: 84, column: 3, scope: !486)
!498 = !DILocation(line: 84, column: 14, scope: !499)
!499 = distinct !DILexicalBlock(scope: !481, file: !2, line: 84, column: 14)
!500 = !DILocation(line: 84, column: 19, scope: !499)
!501 = !DILocation(line: 84, column: 14, scope: !481)
!502 = !DILocation(line: 85, column: 10, scope: !503)
!503 = distinct !DILexicalBlock(scope: !499, file: !2, line: 84, column: 27)
!504 = !DILocation(line: 86, column: 8, scope: !505)
!505 = distinct !DILexicalBlock(scope: !503, file: !2, line: 86, column: 8)
!506 = !DILocation(line: 86, column: 14, scope: !505)
!507 = !DILocation(line: 86, column: 8, scope: !503)
!508 = !DILocation(line: 87, column: 10, scope: !509)
!509 = distinct !DILexicalBlock(scope: !505, file: !2, line: 86, column: 19)
!510 = !DILocation(line: 88, column: 4, scope: !509)
!511 = !DILocation(line: 89, column: 3, scope: !503)
!512 = !DILocation(line: 89, column: 14, scope: !513)
!513 = distinct !DILexicalBlock(scope: !499, file: !2, line: 89, column: 14)
!514 = !DILocation(line: 89, column: 19, scope: !513)
!515 = !DILocation(line: 89, column: 14, scope: !499)
!516 = !DILocation(line: 90, column: 10, scope: !517)
!517 = distinct !DILexicalBlock(scope: !513, file: !2, line: 89, column: 27)
!518 = !DILocation(line: 91, column: 8, scope: !519)
!519 = distinct !DILexicalBlock(scope: !517, file: !2, line: 91, column: 8)
!520 = !DILocation(line: 91, column: 14, scope: !519)
!521 = !DILocation(line: 91, column: 8, scope: !517)
!522 = !DILocation(line: 92, column: 10, scope: !523)
!523 = distinct !DILexicalBlock(scope: !519, file: !2, line: 91, column: 19)
!524 = !DILocation(line: 93, column: 4, scope: !523)
!525 = !DILocation(line: 94, column: 3, scope: !517)
!526 = !DILocation(line: 95, column: 10, scope: !527)
!527 = distinct !DILexicalBlock(scope: !513, file: !2, line: 94, column: 10)
!528 = !DILocation(line: 97, column: 2, scope: !482)
!529 = !DILocation(line: 98, column: 9, scope: !530)
!530 = distinct !DILexicalBlock(scope: !478, file: !2, line: 97, column: 9)
!531 = !DILocation(line: 102, column: 6, scope: !532)
!532 = distinct !DILexicalBlock(scope: !444, file: !2, line: 102, column: 6)
!533 = !DILocation(line: 102, column: 10, scope: !532)
!534 = !DILocation(line: 102, column: 6, scope: !444)
!535 = !DILocation(line: 103, column: 10, scope: !536)
!536 = distinct !DILexicalBlock(scope: !532, file: !2, line: 102, column: 16)
!537 = !DILocation(line: 103, column: 3, scope: !536)
!538 = !DILocation(line: 104, column: 2, scope: !536)
!539 = !DILocation(line: 105, column: 17, scope: !540)
!540 = distinct !DILexicalBlock(scope: !532, file: !2, line: 104, column: 9)
!541 = !DILocation(line: 105, column: 43, scope: !540)
!542 = !DILocation(line: 105, column: 63, scope: !540)
!543 = !DILocation(line: 105, column: 69, scope: !540)
!544 = !DILocation(line: 105, column: 3, scope: !540)
!545 = !DILocation(line: 109, column: 6, scope: !546)
!546 = distinct !DILexicalBlock(scope: !444, file: !2, line: 109, column: 6)
!547 = !DILocation(line: 109, column: 25, scope: !546)
!548 = !DILocation(line: 109, column: 18, scope: !546)
!549 = !DILocation(line: 109, column: 16, scope: !546)
!550 = !DILocation(line: 109, column: 6, scope: !444)
!551 = !DILocation(line: 110, column: 22, scope: !552)
!552 = distinct !DILexicalBlock(scope: !546, file: !2, line: 109, column: 31)
!553 = !DILocation(line: 110, column: 15, scope: !552)
!554 = !DILocation(line: 110, column: 13, scope: !552)
!555 = !DILocation(line: 111, column: 2, scope: !552)
!556 = !DILocation(line: 112, column: 6, scope: !557)
!557 = distinct !DILexicalBlock(scope: !444, file: !2, line: 112, column: 6)
!558 = !DILocation(line: 112, column: 14, scope: !557)
!559 = !DILocation(line: 112, column: 12, scope: !557)
!560 = !DILocation(line: 112, column: 6, scope: !444)
!561 = !DILocation(line: 113, column: 11, scope: !562)
!562 = distinct !DILexicalBlock(scope: !557, file: !2, line: 112, column: 25)
!563 = !DILocation(line: 113, column: 9, scope: !562)
!564 = !DILocation(line: 114, column: 2, scope: !562)
!565 = !DILocation(line: 116, column: 6, scope: !566)
!566 = distinct !DILexicalBlock(scope: !444, file: !2, line: 116, column: 6)
!567 = !DILocation(line: 116, column: 11, scope: !566)
!568 = !DILocation(line: 116, column: 6, scope: !444)
!569 = !DILocation(line: 117, column: 7, scope: !570)
!570 = distinct !DILexicalBlock(scope: !571, file: !2, line: 117, column: 7)
!571 = distinct !DILexicalBlock(scope: !566, file: !2, line: 116, column: 19)
!572 = !DILocation(line: 117, column: 12, scope: !570)
!573 = !DILocation(line: 117, column: 7, scope: !571)
!574 = !DILocation(line: 119, column: 11, scope: !575)
!575 = distinct !DILexicalBlock(scope: !576, file: !2, line: 119, column: 4)
!576 = distinct !DILexicalBlock(scope: !570, file: !2, line: 117, column: 20)
!577 = !DILocation(line: 119, column: 9, scope: !575)
!578 = !DILocation(line: 119, column: 16, scope: !579)
!579 = distinct !DILexicalBlock(scope: !575, file: !2, line: 119, column: 4)
!580 = !DILocation(line: 119, column: 20, scope: !579)
!581 = !DILocation(line: 119, column: 28, scope: !579)
!582 = !DILocation(line: 119, column: 26, scope: !579)
!583 = !DILocation(line: 119, column: 18, scope: !579)
!584 = !DILocation(line: 119, column: 4, scope: !575)
!585 = !DILocation(line: 120, column: 14, scope: !586)
!586 = distinct !DILexicalBlock(scope: !579, file: !2, line: 119, column: 44)
!587 = !DILocation(line: 120, column: 19, scope: !586)
!588 = !DILocation(line: 120, column: 5, scope: !586)
!589 = !DILocation(line: 121, column: 4, scope: !586)
!590 = !DILocation(line: 119, column: 40, scope: !579)
!591 = !DILocation(line: 119, column: 4, scope: !579)
!592 = distinct !{!592, !584, !593, !164}
!593 = !DILocation(line: 121, column: 4, scope: !575)
!594 = !DILocation(line: 122, column: 8, scope: !595)
!595 = distinct !DILexicalBlock(scope: !576, file: !2, line: 122, column: 8)
!596 = !DILocation(line: 122, column: 8, scope: !576)
!597 = !DILocation(line: 124, column: 14, scope: !598)
!598 = distinct !DILexicalBlock(scope: !595, file: !2, line: 122, column: 15)
!599 = !DILocation(line: 124, column: 19, scope: !598)
!600 = !DILocation(line: 124, column: 26, scope: !598)
!601 = !DILocation(line: 124, column: 5, scope: !598)
!602 = !DILocation(line: 125, column: 4, scope: !598)
!603 = !DILocation(line: 126, column: 3, scope: !576)
!604 = !DILocation(line: 127, column: 8, scope: !605)
!605 = distinct !DILexicalBlock(scope: !606, file: !2, line: 127, column: 8)
!606 = distinct !DILexicalBlock(scope: !570, file: !2, line: 126, column: 10)
!607 = !DILocation(line: 127, column: 8, scope: !606)
!608 = !DILocation(line: 129, column: 14, scope: !609)
!609 = distinct !DILexicalBlock(scope: !605, file: !2, line: 127, column: 15)
!610 = !DILocation(line: 129, column: 19, scope: !609)
!611 = !DILocation(line: 129, column: 26, scope: !609)
!612 = !DILocation(line: 129, column: 5, scope: !609)
!613 = !DILocation(line: 130, column: 4, scope: !609)
!614 = !DILocation(line: 132, column: 11, scope: !615)
!615 = distinct !DILexicalBlock(scope: !606, file: !2, line: 132, column: 4)
!616 = !DILocation(line: 132, column: 9, scope: !615)
!617 = !DILocation(line: 132, column: 16, scope: !618)
!618 = distinct !DILexicalBlock(scope: !615, file: !2, line: 132, column: 4)
!619 = !DILocation(line: 132, column: 20, scope: !618)
!620 = !DILocation(line: 132, column: 28, scope: !618)
!621 = !DILocation(line: 132, column: 26, scope: !618)
!622 = !DILocation(line: 132, column: 18, scope: !618)
!623 = !DILocation(line: 132, column: 4, scope: !615)
!624 = !DILocation(line: 133, column: 14, scope: !625)
!625 = distinct !DILexicalBlock(scope: !618, file: !2, line: 132, column: 44)
!626 = !DILocation(line: 133, column: 19, scope: !625)
!627 = !DILocation(line: 133, column: 5, scope: !625)
!628 = !DILocation(line: 134, column: 4, scope: !625)
!629 = !DILocation(line: 132, column: 40, scope: !618)
!630 = !DILocation(line: 132, column: 4, scope: !618)
!631 = distinct !{!631, !623, !632, !164}
!632 = !DILocation(line: 134, column: 4, scope: !615)
!633 = !DILocation(line: 136, column: 2, scope: !571)
!634 = !DILocation(line: 138, column: 9, scope: !635)
!635 = distinct !DILexicalBlock(scope: !444, file: !2, line: 138, column: 2)
!636 = !DILocation(line: 138, column: 7, scope: !635)
!637 = !DILocation(line: 138, column: 14, scope: !638)
!638 = distinct !DILexicalBlock(scope: !635, file: !2, line: 138, column: 2)
!639 = !DILocation(line: 138, column: 18, scope: !638)
!640 = !DILocation(line: 138, column: 37, scope: !638)
!641 = !DILocation(line: 138, column: 30, scope: !638)
!642 = !DILocation(line: 138, column: 28, scope: !638)
!643 = !DILocation(line: 138, column: 16, scope: !638)
!644 = !DILocation(line: 138, column: 2, scope: !635)
!645 = !DILocation(line: 139, column: 7, scope: !646)
!646 = distinct !DILexicalBlock(scope: !647, file: !2, line: 139, column: 7)
!647 = distinct !DILexicalBlock(scope: !638, file: !2, line: 138, column: 48)
!648 = !DILocation(line: 139, column: 12, scope: !646)
!649 = !DILocation(line: 139, column: 7, scope: !647)
!650 = !DILocation(line: 140, column: 13, scope: !651)
!651 = distinct !DILexicalBlock(scope: !646, file: !2, line: 139, column: 20)
!652 = !DILocation(line: 140, column: 18, scope: !651)
!653 = !DILocation(line: 140, column: 4, scope: !651)
!654 = !DILocation(line: 141, column: 3, scope: !651)
!655 = !DILocation(line: 142, column: 13, scope: !656)
!656 = distinct !DILexicalBlock(scope: !646, file: !2, line: 141, column: 10)
!657 = !DILocation(line: 142, column: 18, scope: !656)
!658 = !DILocation(line: 142, column: 4, scope: !656)
!659 = !DILocation(line: 144, column: 2, scope: !647)
!660 = !DILocation(line: 138, column: 44, scope: !638)
!661 = !DILocation(line: 138, column: 2, scope: !638)
!662 = distinct !{!662, !644, !663, !164}
!663 = !DILocation(line: 144, column: 2, scope: !635)
!664 = !DILocation(line: 146, column: 9, scope: !665)
!665 = distinct !DILexicalBlock(scope: !444, file: !2, line: 146, column: 2)
!666 = !DILocation(line: 146, column: 7, scope: !665)
!667 = !DILocation(line: 146, column: 14, scope: !668)
!668 = distinct !DILexicalBlock(scope: !665, file: !2, line: 146, column: 2)
!669 = !DILocation(line: 146, column: 25, scope: !668)
!670 = !DILocation(line: 146, column: 18, scope: !668)
!671 = !DILocation(line: 146, column: 16, scope: !668)
!672 = !DILocation(line: 146, column: 2, scope: !665)
!673 = !DILocation(line: 147, column: 12, scope: !674)
!674 = distinct !DILexicalBlock(scope: !668, file: !2, line: 146, column: 36)
!675 = !DILocation(line: 147, column: 17, scope: !674)
!676 = !DILocation(line: 147, column: 28, scope: !674)
!677 = !DILocation(line: 147, column: 24, scope: !674)
!678 = !DILocation(line: 147, column: 3, scope: !674)
!679 = !DILocation(line: 148, column: 2, scope: !674)
!680 = !DILocation(line: 146, column: 32, scope: !668)
!681 = !DILocation(line: 146, column: 2, scope: !668)
!682 = distinct !{!682, !672, !683, !164}
!683 = !DILocation(line: 148, column: 2, scope: !665)
!684 = !DILocation(line: 149, column: 6, scope: !685)
!685 = distinct !DILexicalBlock(scope: !444, file: !2, line: 149, column: 6)
!686 = !DILocation(line: 149, column: 11, scope: !685)
!687 = !DILocation(line: 149, column: 6, scope: !444)
!688 = !DILocation(line: 151, column: 10, scope: !689)
!689 = distinct !DILexicalBlock(scope: !690, file: !2, line: 151, column: 3)
!690 = distinct !DILexicalBlock(scope: !685, file: !2, line: 149, column: 19)
!691 = !DILocation(line: 151, column: 8, scope: !689)
!692 = !DILocation(line: 151, column: 15, scope: !693)
!693 = distinct !DILexicalBlock(scope: !689, file: !2, line: 151, column: 3)
!694 = !DILocation(line: 151, column: 19, scope: !693)
!695 = !DILocation(line: 151, column: 34, scope: !693)
!696 = !DILocation(line: 151, column: 27, scope: !693)
!697 = !DILocation(line: 151, column: 25, scope: !693)
!698 = !DILocation(line: 151, column: 17, scope: !693)
!699 = !DILocation(line: 151, column: 3, scope: !689)
!700 = !DILocation(line: 152, column: 13, scope: !701)
!701 = distinct !DILexicalBlock(scope: !693, file: !2, line: 151, column: 45)
!702 = !DILocation(line: 152, column: 18, scope: !701)
!703 = !DILocation(line: 152, column: 4, scope: !701)
!704 = !DILocation(line: 153, column: 3, scope: !701)
!705 = !DILocation(line: 151, column: 41, scope: !693)
!706 = !DILocation(line: 151, column: 3, scope: !693)
!707 = distinct !{!707, !699, !708, !164}
!708 = !DILocation(line: 153, column: 3, scope: !689)
!709 = !DILocation(line: 154, column: 2, scope: !690)
!710 = !DILocation(line: 155, column: 1, scope: !444)
!711 = distinct !DISubprogram(name: "print_formated_string", scope: !2, file: !2, line: 158, type: !712, scopeLine: 159, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!712 = !DISubroutineType(types: !713)
!713 = !{null, !77, !28, !4, !25, !51}
!714 = !DILocalVariable(name: "out", arg: 1, scope: !711, file: !2, line: 158, type: !77)
!715 = !DILocation(line: 158, column: 30, scope: !711)
!716 = !DILocalVariable(name: "state", arg: 2, scope: !711, file: !2, line: 158, type: !28)
!717 = !DILocation(line: 158, column: 63, scope: !711)
!718 = !DILocalVariable(name: "flag", arg: 3, scope: !711, file: !2, line: 158, type: !4)
!719 = !DILocation(line: 158, column: 75, scope: !711)
!720 = !DILocalVariable(name: "width", arg: 4, scope: !711, file: !2, line: 158, type: !25)
!721 = !DILocation(line: 158, column: 85, scope: !711)
!722 = !DILocalVariable(name: "p", arg: 5, scope: !711, file: !2, line: 158, type: !51)
!723 = !DILocation(line: 158, column: 104, scope: !711)
!724 = !DILocalVariable(name: "pad", scope: !711, file: !2, line: 160, type: !25)
!725 = !DILocation(line: 160, column: 6, scope: !711)
!726 = !DILocation(line: 160, column: 12, scope: !711)
!727 = !DILocation(line: 160, column: 27, scope: !711)
!728 = !DILocation(line: 160, column: 20, scope: !711)
!729 = !DILocation(line: 160, column: 18, scope: !711)
!730 = !DILocation(line: 161, column: 6, scope: !731)
!731 = distinct !DILexicalBlock(scope: !711, file: !2, line: 161, column: 6)
!732 = !DILocation(line: 161, column: 10, scope: !731)
!733 = !DILocation(line: 161, column: 6, scope: !711)
!734 = !DILocation(line: 162, column: 7, scope: !735)
!735 = distinct !DILexicalBlock(scope: !731, file: !2, line: 161, column: 15)
!736 = !DILocation(line: 163, column: 2, scope: !735)
!737 = !DILocation(line: 165, column: 6, scope: !738)
!738 = distinct !DILexicalBlock(scope: !711, file: !2, line: 165, column: 6)
!739 = !DILocation(line: 165, column: 11, scope: !738)
!740 = !DILocation(line: 165, column: 18, scope: !738)
!741 = !DILocation(line: 165, column: 21, scope: !738)
!742 = !DILocation(line: 165, column: 26, scope: !738)
!743 = !DILocation(line: 165, column: 6, scope: !711)
!744 = !DILocalVariable(name: "i", scope: !745, file: !2, line: 166, type: !25)
!745 = distinct !DILexicalBlock(scope: !746, file: !2, line: 166, column: 3)
!746 = distinct !DILexicalBlock(scope: !738, file: !2, line: 165, column: 35)
!747 = !DILocation(line: 166, column: 12, scope: !745)
!748 = !DILocation(line: 166, column: 8, scope: !745)
!749 = !DILocation(line: 166, column: 19, scope: !750)
!750 = distinct !DILexicalBlock(scope: !745, file: !2, line: 166, column: 3)
!751 = !DILocation(line: 166, column: 23, scope: !750)
!752 = !DILocation(line: 166, column: 21, scope: !750)
!753 = !DILocation(line: 166, column: 3, scope: !745)
!754 = !DILocation(line: 167, column: 13, scope: !755)
!755 = distinct !DILexicalBlock(scope: !750, file: !2, line: 166, column: 33)
!756 = !DILocation(line: 167, column: 18, scope: !755)
!757 = !DILocation(line: 167, column: 4, scope: !755)
!758 = !DILocation(line: 168, column: 3, scope: !755)
!759 = !DILocation(line: 166, column: 29, scope: !750)
!760 = !DILocation(line: 166, column: 3, scope: !750)
!761 = distinct !{!761, !753, !762, !164}
!762 = !DILocation(line: 168, column: 3, scope: !745)
!763 = !DILocation(line: 169, column: 2, scope: !746)
!764 = !DILocation(line: 171, column: 2, scope: !711)
!765 = !DILocation(line: 171, column: 11, scope: !766)
!766 = distinct !DILexicalBlock(scope: !767, file: !2, line: 171, column: 2)
!767 = distinct !DILexicalBlock(scope: !711, file: !2, line: 171, column: 2)
!768 = !DILocation(line: 171, column: 10, scope: !766)
!769 = !DILocation(line: 171, column: 13, scope: !766)
!770 = !DILocation(line: 171, column: 2, scope: !767)
!771 = !DILocation(line: 172, column: 12, scope: !772)
!772 = distinct !DILexicalBlock(scope: !766, file: !2, line: 171, column: 27)
!773 = !DILocation(line: 172, column: 17, scope: !772)
!774 = !DILocation(line: 172, column: 25, scope: !772)
!775 = !DILocation(line: 172, column: 24, scope: !772)
!776 = !DILocation(line: 172, column: 3, scope: !772)
!777 = !DILocation(line: 173, column: 2, scope: !772)
!778 = !DILocation(line: 171, column: 23, scope: !766)
!779 = !DILocation(line: 171, column: 2, scope: !766)
!780 = distinct !{!780, !770, !781, !164}
!781 = !DILocation(line: 173, column: 2, scope: !767)
!782 = !DILocation(line: 175, column: 6, scope: !783)
!783 = distinct !DILexicalBlock(scope: !711, file: !2, line: 175, column: 6)
!784 = !DILocation(line: 175, column: 11, scope: !783)
!785 = !DILocation(line: 175, column: 6, scope: !711)
!786 = !DILocalVariable(name: "i", scope: !787, file: !2, line: 176, type: !25)
!787 = distinct !DILexicalBlock(scope: !788, file: !2, line: 176, column: 3)
!788 = distinct !DILexicalBlock(scope: !783, file: !2, line: 175, column: 19)
!789 = !DILocation(line: 176, column: 12, scope: !787)
!790 = !DILocation(line: 176, column: 8, scope: !787)
!791 = !DILocation(line: 176, column: 19, scope: !792)
!792 = distinct !DILexicalBlock(scope: !787, file: !2, line: 176, column: 3)
!793 = !DILocation(line: 176, column: 23, scope: !792)
!794 = !DILocation(line: 176, column: 21, scope: !792)
!795 = !DILocation(line: 176, column: 3, scope: !787)
!796 = !DILocation(line: 177, column: 13, scope: !797)
!797 = distinct !DILexicalBlock(scope: !792, file: !2, line: 176, column: 33)
!798 = !DILocation(line: 177, column: 18, scope: !797)
!799 = !DILocation(line: 177, column: 4, scope: !797)
!800 = !DILocation(line: 178, column: 3, scope: !797)
!801 = !DILocation(line: 176, column: 29, scope: !792)
!802 = !DILocation(line: 176, column: 3, scope: !792)
!803 = distinct !{!803, !795, !804, !164}
!804 = !DILocation(line: 178, column: 3, scope: !787)
!805 = !DILocation(line: 179, column: 2, scope: !788)
!806 = !DILocation(line: 180, column: 1, scope: !711)
!807 = distinct !DISubprogram(name: "strcpy", scope: !2, file: !2, line: 24, type: !808, scopeLine: 24, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!808 = !DISubroutineType(types: !809)
!809 = !{!22, !810, !811}
!810 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !22)
!811 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !51)
!812 = !DILocalVariable(name: "dst", arg: 1, scope: !807, file: !2, line: 24, type: !810)
!813 = !DILocation(line: 24, column: 36, scope: !807)
!814 = !DILocalVariable(name: "src", arg: 2, scope: !807, file: !2, line: 24, type: !811)
!815 = !DILocation(line: 24, column: 62, scope: !807)
!816 = !DILocalVariable(name: "ret", scope: !807, file: !2, line: 25, type: !22)
!817 = !DILocation(line: 25, column: 8, scope: !807)
!818 = !DILocation(line: 25, column: 14, scope: !807)
!819 = !DILocation(line: 27, column: 2, scope: !807)
!820 = !DILocation(line: 28, column: 11, scope: !821)
!821 = distinct !DILexicalBlock(scope: !807, file: !2, line: 27, column: 5)
!822 = !DILocation(line: 28, column: 10, scope: !821)
!823 = !DILocation(line: 28, column: 4, scope: !821)
!824 = !DILocation(line: 28, column: 8, scope: !821)
!825 = !DILocation(line: 29, column: 6, scope: !821)
!826 = !DILocation(line: 30, column: 6, scope: !821)
!827 = !DILocation(line: 32, column: 2, scope: !821)
!828 = !DILocation(line: 32, column: 12, scope: !807)
!829 = !DILocation(line: 32, column: 11, scope: !807)
!830 = !DILocation(line: 32, column: 16, scope: !807)
!831 = distinct !{!831, !819, !832, !164}
!832 = !DILocation(line: 32, column: 23, scope: !807)
!833 = !DILocation(line: 34, column: 9, scope: !807)
!834 = !DILocation(line: 34, column: 2, scope: !807)
!835 = !DILocalVariable(name: "buf", arg: 1, scope: !19, file: !2, line: 37, type: !22)
!836 = !DILocation(line: 37, column: 34, scope: !19)
!837 = !DILocalVariable(name: "val", arg: 2, scope: !19, file: !2, line: 37, type: !23)
!838 = !DILocation(line: 37, column: 58, scope: !19)
!839 = !DILocalVariable(name: "base", arg: 3, scope: !19, file: !2, line: 37, type: !24)
!840 = !DILocation(line: 37, column: 76, scope: !19)
!841 = !DILocalVariable(name: "uppercasedigits", arg: 4, scope: !19, file: !2, line: 37, type: !25)
!842 = !DILocation(line: 37, column: 86, scope: !19)
!843 = !DILocation(line: 41, column: 6, scope: !844)
!844 = distinct !DILexicalBlock(scope: !19, file: !2, line: 41, column: 6)
!845 = !DILocation(line: 41, column: 10, scope: !844)
!846 = !DILocation(line: 41, column: 6, scope: !19)
!847 = !DILocation(line: 42, column: 23, scope: !848)
!848 = distinct !DILexicalBlock(scope: !844, file: !2, line: 41, column: 16)
!849 = !DILocation(line: 42, column: 28, scope: !848)
!850 = !DILocation(line: 42, column: 34, scope: !848)
!851 = !DILocation(line: 42, column: 32, scope: !848)
!852 = !DILocation(line: 42, column: 40, scope: !848)
!853 = !DILocation(line: 42, column: 46, scope: !848)
!854 = !DILocation(line: 42, column: 9, scope: !848)
!855 = !DILocation(line: 42, column: 7, scope: !848)
!856 = !DILocation(line: 43, column: 7, scope: !857)
!857 = distinct !DILexicalBlock(scope: !848, file: !2, line: 43, column: 7)
!858 = !DILocation(line: 43, column: 7, scope: !848)
!859 = !DILocation(line: 44, column: 25, scope: !860)
!860 = distinct !DILexicalBlock(scope: !857, file: !2, line: 43, column: 24)
!861 = !DILocation(line: 44, column: 31, scope: !860)
!862 = !DILocation(line: 44, column: 29, scope: !860)
!863 = !DILocation(line: 44, column: 13, scope: !860)
!864 = !DILocation(line: 44, column: 8, scope: !860)
!865 = !DILocation(line: 44, column: 11, scope: !860)
!866 = !DILocation(line: 45, column: 3, scope: !860)
!867 = !DILocation(line: 46, column: 19, scope: !868)
!868 = distinct !DILexicalBlock(scope: !857, file: !2, line: 45, column: 10)
!869 = !DILocation(line: 46, column: 25, scope: !868)
!870 = !DILocation(line: 46, column: 23, scope: !868)
!871 = !DILocation(line: 46, column: 13, scope: !868)
!872 = !DILocation(line: 46, column: 8, scope: !868)
!873 = !DILocation(line: 46, column: 11, scope: !868)
!874 = !DILocation(line: 48, column: 2, scope: !848)
!875 = !DILocation(line: 49, column: 3, scope: !19)
!876 = !DILocation(line: 49, column: 7, scope: !19)
!877 = !DILocation(line: 51, column: 9, scope: !19)
!878 = !DILocation(line: 51, column: 2, scope: !19)
!879 = distinct !DISubprogram(name: "strlen", scope: !2, file: !2, line: 12, type: !880, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!880 = !DISubroutineType(types: !881)
!881 = !{!447, !51}
!882 = !DILocalVariable(name: "s", arg: 1, scope: !879, file: !2, line: 12, type: !51)
!883 = !DILocation(line: 12, column: 34, scope: !879)
!884 = !DILocalVariable(name: "len", scope: !879, file: !2, line: 13, type: !447)
!885 = !DILocation(line: 13, column: 9, scope: !879)
!886 = !DILocation(line: 15, column: 6, scope: !879)
!887 = !DILocation(line: 16, column: 2, scope: !879)
!888 = !DILocation(line: 16, column: 10, scope: !879)
!889 = !DILocation(line: 16, column: 9, scope: !879)
!890 = !DILocation(line: 16, column: 12, scope: !879)
!891 = !DILocation(line: 17, column: 4, scope: !892)
!892 = distinct !DILexicalBlock(scope: !879, file: !2, line: 16, column: 21)
!893 = !DILocation(line: 18, column: 6, scope: !892)
!894 = distinct !{!894, !887, !895, !164}
!895 = !DILocation(line: 19, column: 2, scope: !879)
!896 = !DILocation(line: 21, column: 9, scope: !879)
!897 = !DILocation(line: 21, column: 2, scope: !879)
